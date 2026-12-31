//! Matches markets with their cheapest suppliers, the most profitable trades first.
//!
//! Each market asks separately for goods from its own country, from frontiers, and from abroad, or
//! rather for the goods at each of its [`Place`]s: what is cheapest may take long to arrive, and
//! another supplier may be in time for an earlier market day.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use defs::{Defs, GoodId, IdVec, NodeId};

use super::booking::{Booking, Desk};
use super::network::Network;
use super::standing::Place;
use super::suppliers::{Answer, Suppliers};
use super::terms::Map;
use super::trades::Trade;
use crate::diplomacy::Borders;

/// A market asking for goods. The best trade comes first, and of equally good ones the one with
/// the first IDs, but those that a priority on their way holds up come after all others.
#[derive(Clone, Copy, Debug)]
struct Call {
    waits: bool,
    /// Pounds per ton. What it was when last looked at, which is never less than it is now.
    profit: f64,
    good: GoodId,
    /// One of the places at the market's node.
    market: Place,
}

pub(super) struct Exchange<'a> {
    defs: &'a Defs,
    map: Map,
    /// `None` for goods that nobody has to spare.
    suppliers: IdVec<GoodId, Option<Suppliers>>,
    /// By place, whether the market needs no more of such goods this week.
    supplied: IdVec<GoodId, Vec<bool>>,
    calls: BinaryHeap<Call>,
}

impl<'a> Exchange<'a> {
    /// For links filled up to `ceiling`.
    pub(super) fn new(desk: &Desk<'a>, ceiling: f64) -> Self {
        let (state, defs) = (&*desk.state, desk.defs);
        let borders = Borders::new(state, defs);
        let mut network = Network::new(state, defs, desk.roster, &borders);
        network.update(state, defs, ceiling, state.links.level.ids());
        let nodes = || state.nodes.owner.ids();
        let map = Map { borders, network };
        let suppliers: IdVec<GoodId, Option<Suppliers>> = defs
            .goods
            .ids()
            .map(|good| {
                let sellers: Vec<NodeId> = nodes()
                    .filter(|node| desk.outlook.sends(defs, *node, good))
                    .collect();
                if sellers.is_empty() {
                    return None;
                }
                let tons = defs.goods[good].tons_per_unit;
                let prices = desk.outlook.prices(good);
                let limit = nodes()
                    .filter(|node| desk.outlook.can_want(*node, good))
                    .map(|node| prices[node] / tons)
                    .fold(0.0, f64::max);
                Some(Suppliers::new(
                    defs,
                    &desk.outlook,
                    good,
                    &sellers,
                    &map,
                    limit,
                ))
            })
            .collect();
        let supplied = suppliers
            .iter()
            .map(|s| vec![false; s.as_ref().map_or(0, |s| s.standing().places())])
            .collect();
        let mut exchange = Self {
            defs,
            map,
            suppliers,
            supplied,
            calls: BinaryHeap::new(),
        };
        for good in defs.goods.ids() {
            let places = exchange.suppliers[good]
                .as_ref()
                .map_or(0, |s| s.standing().places());
            for place in 0..places {
                exchange.call(desk, good, Place(place as u32));
            }
        }
        exchange
    }

    /// Book the best trade there is, over and over, until none is left that pays and fits below
    /// `ceiling`. Every booking uses up part of a link, a port, a stock, or a market, so this ends.
    pub(super) fn trade(&mut self, desk: &mut Desk, ceiling: f64) {
        let mut too_dear = Vec::new();
        while let Some(call) = self.calls.pop() {
            let Call { good, market, .. } = call;
            let Some(trade) = self.answer(desk, call) else {
                continue;
            };
            let Some(suppliers) = &mut self.suppliers[good] else {
                continue;
            };
            match desk.book(&self.map.network, &trade, ceiling) {
                Booking::Sent => {
                    let used = trade.route.iter().map(|hop| hop.link);
                    self.map
                        .network
                        .update(desk.state, self.defs, ceiling, used);
                }
                Booking::Full(link) => suppliers.bar(link),
                Booking::Unpaid => suppliers.sold_out(trade.from),
                Booking::Unwanted => {
                    self.supplied[good][market.0 as usize] = true;
                    continue;
                }
                Booking::TooDear => {
                    too_dear.push((good, market));
                    continue;
                }
            }
            self.calls.push(call);
        }
        for (good, market) in too_dear {
            self.call(desk, good, market);
        }
    }

    /// The trade that a market has called for, if it is still the best there is. Otherwise the
    /// market calls again with what it can get now, if anything.
    fn answer(&mut self, desk: &Desk, call: Call) -> Option<Trade> {
        let Call { good, market, .. } = call;
        let suppliers = self.suppliers[good].as_mut()?;
        let prices = desk.outlook.prices(good);
        let node = suppliers.standing().node_of(market);
        let pays = prices[node] / self.defs.goods[good].tons_per_unit;
        let next = self.calls.peek().filter(|next| next.waits == call.waits);
        let next = next.map_or(0.0, |next| next.profit);
        let offer = match suppliers.ask(&self.map, market, next) {
            Answer::Offer(offer) => offer,
            // Less than the next call offers, so that one comes first now.
            Answer::AtMost(profit) => {
                if profit > 0.0 {
                    self.calls.push(Call { profit, ..call });
                }
                return None;
            }
        };
        if pays - offer.landed < call.profit {
            self.call_with_offer(desk, good, market, Answer::Offer(offer));
            return None;
        }
        if !desk.outlook.sends(self.defs, offer.seller, good) {
            suppliers.sold_out(offer.seller);
        }
        let Some(route) = suppliers.route(&self.map, &offer) else {
            self.calls.push(call);
            return None;
        };
        let duty = self.map.borders.duty_rate(good, offer.seller, node);
        let trade = Trade {
            good,
            from: offer.seller,
            to: node,
            duty: duty * prices[offer.seller],
            route,
        };
        if !call.waits && trade.is_held_up(desk.state, self.defs) {
            let waits = true;
            self.calls.push(Call { waits, ..call });
            return None;
        }
        Some(trade)
    }

    /// Fill links up to `ceiling`, which must be more than before.
    pub(super) fn raise(&mut self, desk: &Desk, ceiling: f64) {
        let all = desk.state.links.level.ids();
        let reopened = self.map.network.update(desk.state, self.defs, ceiling, all);
        for good in self.defs.goods.ids() {
            let Some(suppliers) = &mut self.suppliers[good] else {
                continue;
            };
            let mut markets = suppliers.reopen(&self.map, &reopened);
            markets.sort_unstable();
            markets.dedup();
            for market in markets {
                self.call(desk, good, market);
            }
        }
    }

    /// Let a market ask for a good, if there may be a supplier that pays off and it wants any.
    fn call(&mut self, desk: &Desk, good: GoodId, market: Place) {
        if self.supplied[good][market.0 as usize] {
            return;
        }
        let Some(suppliers) = &mut self.suppliers[good] else {
            return;
        };
        let node = suppliers.standing().node_of(market);
        if !desk.outlook.can_want(node, good) {
            return;
        }
        let answer = suppliers.ask(&self.map, market, f64::INFINITY);
        self.call_with_offer(desk, good, market, answer);
    }

    fn call_with_offer(&mut self, desk: &Desk, good: GoodId, market: Place, answer: Answer) {
        let profit = match answer {
            Answer::AtMost(profit) => profit,
            Answer::Offer(offer) => {
                let Some(suppliers) = &self.suppliers[good] else {
                    return;
                };
                let node = suppliers.standing().node_of(market);
                let tons = self.defs.goods[good].tons_per_unit;
                let (at, landed) = ((node, good), offer.landed * tons);
                let wanted = desk
                    .outlook
                    .wanted(desk.state, self.defs, at, landed, offer.days);
                if wanted * tons < self.defs.economy.freight.smallest_shipment {
                    self.supplied[good][market.0 as usize] = true;
                    return;
                }
                desk.outlook.prices(good)[node] / tons - offer.landed
            }
        };
        if profit > 0.0 {
            self.calls.push(Call {
                waits: false,
                profit,
                good,
                market,
            });
        }
    }
}

impl Ord for Call {
    fn cmp(&self, other: &Self) -> Ordering {
        let ids = |call: &Self| (call.good, call.market);
        let waits = other.waits.cmp(&self.waits);
        waits
            .then_with(|| self.profit.total_cmp(&other.profit))
            .then_with(|| ids(other).cmp(&ids(self)))
    }
}

impl PartialOrd for Call {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Call {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Call {}
