//! Finds the trades that pay from one origin, the best first, without looking at places that no
//! profitable trade leads through.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use defs::{Defs, GoodId, IdVec, LinkId, NodeId};

use super::bids::Bids;
use super::links::transit_days;
use super::network::Network;
use super::outlook::Outlook;
use super::trades::{carries_first, Trade};
use crate::diplomacy::{duty_rate, Borders};
use crate::graph::Ranked;
use crate::state::State;

/// Pounds per ton. Rounding can put two equal routes in the wrong order by far less than this.
const SLACK: f64 = 1e-9;

/// One link of a route, in the direction travelled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Hop {
    pub(super) from: NodeId,
    pub(super) to: NodeId,
    pub(super) link: LinkId,
}

/// The markets and routes at the start of a round, which is what its trades are chosen by.
#[derive(Clone, Copy)]
pub(super) struct View<'a> {
    pub(super) state: &'a State,
    pub(super) defs: &'a Defs,
    pub(super) outlook: &'a Outlook,
    pub(super) borders: &'a Borders,
    pub(super) network: &'a Network,
    pub(super) bids: &'a Bids,
}

/// The best way to a node found so far.
#[derive(Clone, Copy, Debug)]
struct Label {
    /// The search it belongs to. Labels of earlier ones count as missing.
    search: u32,
    /// Pounds per ton.
    cost: f64,
    /// Of equally cheap ways the one with fewer links is taken, and of those the one that
    /// arrives by the first link, so the choice does not depend on the order of the search.
    links: u32,
    last: Hop,
    traded: bool,
}

/// What a search came across.
#[derive(Default)]
pub(super) struct Found {
    pub(super) trades: Vec<Trade>,
    /// Whether there are no more trades than these.
    pub(super) complete: bool,
    /// Whether a full link was in the way.
    pub(super) blocked: bool,
}

/// Room to work in, kept from one search to the next.
pub(super) struct Search {
    number: u32,
    labels: IdVec<NodeId, Label>,
    reached: Vec<NodeId>,
    /// Nodes to go on from, by the most that a trade through them can earn.
    frontier: BinaryHeap<(Ranked, Reverse<u32>)>,
    /// Destinations, by what a trade with them earns.
    ripe: BinaryHeap<Ranked>,
}

impl Search {
    pub(super) fn new(nodes: usize) -> Self {
        let nowhere = Label {
            search: 0,
            cost: f64::INFINITY,
            links: 0,
            last: Hop {
                from: NodeId(0),
                to: NodeId(0),
                link: LinkId(0),
            },
            traded: false,
        };
        Self {
            number: 0,
            labels: (0..nodes).map(|_| nowhere).collect(),
            reached: Vec::new(),
            frontier: BinaryHeap::new(),
            ripe: BinaryHeap::new(),
        }
    }

    /// The trades with a good from `from` by falling profit per ton: up to `count` of them, after
    /// the best `skipped`.
    pub(super) fn run(
        &mut self,
        view: View,
        good: GoodId,
        from: NodeId,
        (skipped, count): (usize, usize),
    ) -> Found {
        self.start(from);
        let tons = view.defs.goods[good].tons_per_unit;
        let ask = view.state.nodes.market[from].price[good] / tons;
        let mut found = Found::default();
        let mut passed = 0;
        self.frontier.push((
            Ranked {
                rank: view.bids.at(from, good) - ask,
                node: from,
            },
            Reverse(0),
        ));
        loop {
            // Whatever is still to come earns at most this.
            let bound = self.frontier.peek().map_or(f64::NEG_INFINITY, |f| f.0.rank);
            while let Some(best) = self.ripe.peek().copied() {
                if best.rank <= bound + SLACK {
                    break;
                }
                self.ripe.pop();
                let Some(trade) = self.trade(view, good, from, best) else {
                    continue;
                };
                passed += 1;
                if passed > skipped {
                    found.trades.push(trade);
                }
                if found.trades.len() == count {
                    return found;
                }
            }
            let Some((Ranked { rank, node }, Reverse(links))) = self.frontier.pop() else {
                found.complete = true;
                return found;
            };
            let label = self.labels[node];
            let left = view.bids.at(node, good) - ask - label.cost;
            if label.links != links || left != rank {
                // A better way to this node was found in the meantime.
                continue;
            }
            if node != from {
                let rank = profit_per_ton(view, good, from, node, label.cost);
                if rank > 0.0 && view.borders.may_trade(from, node) {
                    self.ripe.push(Ranked { rank, node });
                }
            }
            found.blocked |= self.go_on(view, good, from, node, ask);
        }
    }

    /// Nodes that the last search found worth reaching, and the link it reached each by.
    pub(super) fn reached(&self) -> impl Iterator<Item = (NodeId, LinkId)> + '_ {
        let nodes = self.reached.iter();
        nodes.map(|node| (*node, self.labels[*node].last.link))
    }

    fn start(&mut self, from: NodeId) {
        self.number += 1;
        self.reached.clear();
        self.frontier.clear();
        self.ripe.clear();
        let label = &mut self.labels[from];
        (label.search, label.cost, label.links) = (self.number, 0.0, 0);
        label.traded = true;
    }

    /// Look at every link from `node`. Returns whether a full one was among them.
    fn go_on(&mut self, view: View, good: GoodId, from: NodeId, node: NodeId, ask: f64) -> bool {
        let mut blocked = false;
        let here = self.labels[node];
        for exit in view.network.graph.exits(node) {
            let (to, link) = (exit.to, exit.link);
            let Some(cost) = view.network.now(link) else {
                blocked |= view.network.normal(link).is_some();
                continue;
            };
            let cost = here.cost + cost;
            let rank = view.bids.at(to, good) - ask - cost;
            if rank < -SLACK || !(node == from || view.borders.may_pass(from, node, to)) {
                continue;
            }
            let links = here.links + 1;
            let label = &mut self.labels[to];
            let new = label.search != self.number;
            let last = Hop {
                from: node,
                to,
                link,
            };
            if new || cost < label.cost || (cost == label.cost && links < label.links) {
                if new {
                    self.reached.push(to);
                }
                *label = Label {
                    search: self.number,
                    cost,
                    links,
                    last,
                    traded: false,
                };
                let next = Ranked { rank, node: to };
                self.frontier.push((next, Reverse(links)));
            } else if cost == label.cost && links == label.links && link < label.last.link {
                label.last = last;
            }
        }
        blocked
    }

    /// The trade with a destination, if its market can take more.
    fn trade(&mut self, view: View, good: GoodId, from: NodeId, best: Ranked) -> Option<Trade> {
        let to = best.node;
        let label = &mut self.labels[to];
        if std::mem::replace(&mut label.traded, true) {
            return None;
        }
        let View { state, defs, .. } = view;
        let price = |node: NodeId| state.nodes.market[node].price[good];
        let tons = defs.goods[good].tons_per_unit;
        let duty = duty_rate(state, defs, good, from, to) * price(from);
        let profit = price(to) - price(from) - label.cost * tons - duty;
        let route = self.route(to);
        let days = route.iter().map(|hop| transit_days(defs, hop.link) as usize);
        let landed = price(to) - profit;
        let wanted =
            view.outlook
                .wanted_before(state, defs, (to, good), landed, days.sum::<usize>());
        if wanted * tons < defs.economy.freight.smallest_shipment {
            return None;
        }
        let mut priorities = route.iter().map(|hop| state.links.priority[hop.link]);
        Some(Trade {
            good,
            from,
            to,
            duty,
            profit_per_ton: best.rank,
            waits: priorities.any(|priority| !carries_first(defs, priority, good)),
            route,
        })
    }

    fn route(&self, to: NodeId) -> Vec<Hop> {
        let mut at = self.labels[to];
        let mut route = Vec::with_capacity(at.links as usize);
        while at.links > 0 {
            route.push(at.last);
            at = self.labels[at.last.from];
        }
        route.reverse();
        route
    }
}

fn profit_per_ton(view: View, good: GoodId, from: NodeId, to: NodeId, freight: f64) -> f64 {
    let price = |node: NodeId| view.state.nodes.market[node].price[good];
    let tons = view.defs.goods[good].tons_per_unit;
    let before_duty = price(to) - price(from) - freight * tons;
    if before_duty <= 0.0 {
        return before_duty;
    }
    let duty = duty_rate(view.state, view.defs, good, from, to) * price(from);
    (before_duty - duty) / tons
}
