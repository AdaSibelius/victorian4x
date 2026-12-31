//! The cheapest goods that can be had at every place, and how they get there: one search from all
//! sellers at once, which starts at the price that each asks. It can stop anywhere and go on
//! later, and when something becomes dearer, only what depended on it is looked for again.

mod repair;

use defs::{LinkId, NodeId};

use super::frontier::Frontier;
use super::standing::{Party, Place, Standing};
use super::terms::{Map, Terms};

/// Where the cheapest goods that can be had at a place come from.
#[derive(Clone, Copy, Debug)]
pub(super) struct Label {
    /// Tariff, in pounds per ton, for goods that may not leave the country again.
    toll: f64,
    /// What the last link cost when this was found. Links only become dearer, so what is found
    /// here is never too dear.
    pub(super) rate: f64,
    pub(super) seller: NodeId,
    pub(super) link: LinkId,
    pub(super) days: u32,
    origin: Party,
}

const NOTHING: Label = Label {
    toll: 0.0,
    rate: 0.0,
    seller: NodeId(0),
    link: LinkId(0),
    days: 0,
    origin: 0,
};

/// Intrusive parent/child/sibling links packed into 16 bytes per place.
#[derive(Clone, Copy)]
pub(super) struct TreeLinks {
    parent: Place,
    first_child: Place,
    prev_sibling: Place,
    next_sibling: Place,
}

pub(super) const EMPTY_TREE: TreeLinks = TreeLinks {
    parent: Place::NONE,
    first_child: Place::NONE,
    prev_sibling: Place::NONE,
    next_sibling: Place::NONE,
};

pub(super) struct Search {
    /// By place, pounds per ton: what the seller asks, freight, and tariff. Infinite where nothing
    /// gets to.
    cost: Vec<f64>,
    /// Whether the search has gone on from each place.
    led_on: Vec<bool>,
    tree: Vec<TreeLinks>,
    labels: Vec<Label>,
    frontier: Frontier,
    open: Vec<Place>,
    lost: Vec<Place>,
}

impl Search {
    pub(super) fn new(standing: &Standing) -> Self {
        let places = standing.places();
        Self {
            cost: vec![f64::INFINITY; places],
            led_on: vec![false; places],
            tree: vec![EMPTY_TREE; places],
            labels: vec![NOTHING; places],
            frontier: Frontier::new(places),
            open: Vec::new(),
            lost: Vec::new(),
        }
    }

    pub(super) fn cost(&self, place: Place) -> f64 {
        self.cost[place.0 as usize]
    }

    pub(super) fn parent(&self, place: Place) -> Place {
        self.tree[place.0 as usize].parent
    }

    pub(super) fn label(&self, place: Place) -> &Label {
        &self.labels[place.0 as usize]
    }

    /// Everything that the search still finds costs at least this per ton.
    pub(super) fn floor(&self) -> f64 {
        self.frontier.floor()
    }

    /// Go on from the cheapest places that it has not gone on from, at most `most` of them.
    /// Appends reached places into `reached` when provided.
    pub(super) fn go_on(
        &mut self,
        map: &Map,
        standing: &Standing,
        terms: &Terms,
        most: usize,
        mut reached: Option<&mut Vec<Place>>,
    ) {
        let limit = terms.limit();
        let has_barred = terms.has_barred();
        let mut count = 0;
        while count < most {
            let Some((cost, place)) = self.frontier.pop() else {
                break;
            };
            let idx = place.0 as usize;
            if self.led_on[idx] || self.cost[idx] != cost {
                continue;
            }
            self.led_on[idx] = true;
            count += 1;
            if let Some(out) = reached.as_deref_mut() {
                out.push(place);
            }
            let (node, may_leave) = standing.meta(place);
            let label = self.labels[idx];
            if may_leave {
                debug_assert_eq!(label.toll, 0.0);
                let slot_row = standing.slot_row(label.origin);
                for &exit in map.network.graph.exits(node) {
                    let rate = if has_barred {
                        terms.rate(map, exit.link)
                    } else {
                        map.network.now(exit.link)
                    };
                    let freight = cost + rate;
                    if freight >= limit {
                        continue;
                    }
                    let Some((next, next_may_leave)) = standing.onward_from_row(slot_row, exit.to)
                    else {
                        continue;
                    };
                    if freight >= self.cost[next.0 as usize] {
                        continue;
                    }
                    let (next_cost, next_label) = if next_may_leave {
                        let days = label.days + map.network.days(exit.link);
                        (
                            freight,
                            Label {
                                toll: 0.0,
                                rate,
                                link: exit.link,
                                days,
                                ..label
                            },
                        )
                    } else {
                        step_cost(
                            map,
                            terms,
                            &label,
                            freight,
                            (exit.to, false),
                            (exit.link, rate),
                        )
                    };
                    self.improve(map, standing, terms, (next, place), next_cost, next_label);
                }
            } else {
                let node_gov = map.borders.governor(node);
                let node_tp = map.borders.is_treaty_port(node);
                for &exit in map.network.domestic_exits(node) {
                    let rate = if has_barred {
                        terms.rate(map, exit.link)
                    } else {
                        map.network.now(exit.link)
                    };
                    let freight = cost + rate;
                    if freight >= limit {
                        continue;
                    }
                    let next = standing.domestic_place(exit.to);
                    if freight >= self.cost[next.0 as usize] {
                        continue;
                    }
                    let (next_cost, next_label) =
                        if !node_tp && map.borders.governor(exit.to) == node_gov {
                            let days = label.days + map.network.days(exit.link);
                            (
                                freight,
                                Label {
                                    rate,
                                    link: exit.link,
                                    days,
                                    ..label
                                },
                            )
                        } else {
                            step_cost(
                                map,
                                terms,
                                &label,
                                freight,
                                (exit.to, false),
                                (exit.link, rate),
                            )
                        };
                    self.improve(map, standing, terms, (next, place), next_cost, next_label);
                }
            }
        }
    }

    pub(super) fn start(&mut self, map: &Map, standing: &Standing, terms: &Terms, seller: NodeId) {
        let place = standing.home(seller);
        let label = Label {
            seller,
            origin: standing.holder(seller),
            ..NOTHING
        };
        self.improve(
            map,
            standing,
            terms,
            (place, place),
            terms.ask(seller),
            label,
        );
    }

    /// Take note of goods that get to a place, if they are the cheapest there. Where others have
    /// been brought to from here is looked for again: what is cheaper here may be dearer behind
    /// the next border, since tariffs depend on the price.
    pub(super) fn improve(
        &mut self,
        map: &Map,
        standing: &Standing,
        terms: &Terms,
        (place, parent): (Place, Place),
        cost: f64,
        label: Label,
    ) {
        let idx = place.0 as usize;
        if cost >= self.cost[idx] || cost >= terms.limit() {
            return;
        }
        self.cost[idx] = cost;
        self.set_parent(place, parent);
        self.labels[idx] = label;
        self.frontier.push_or_decrease(place, cost);
        if std::mem::take(&mut self.led_on[idx]) {
            self.open.clear();
            self.lost.clear();
            self.push_children(place);
            let next = std::mem::take(&mut self.open);
            self.replace(map, standing, terms, &next);
            self.open = next;
        }
    }
}

/// Within a country, goods that have paid once do not get their money back.
fn step_cost(
    map: &Map,
    terms: &Terms,
    here: &Label,
    freight: f64,
    (to, may_leave): (NodeId, bool),
    (link, rate): (LinkId, f64),
) -> (f64, Label) {
    let toll = if may_leave {
        0.0
    } else {
        here.toll.max(terms.duty(map, here.seller, to))
    };
    let label = Label {
        toll,
        rate,
        seller: here.seller,
        link,
        days: here.days + map.network.days(link),
        origin: here.origin,
    };
    (freight + (toll - here.toll), label)
}
