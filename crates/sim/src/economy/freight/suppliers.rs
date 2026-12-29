//! Tells every market its cheapest suppliers of one good, and the ways from there.

use defs::{Defs, GoodId, LinkId, NodeId};

use super::outlook::Outlook;
use super::search::Search;
use super::standing::Place;
use super::terms::{Map, Terms};

/// Places that the search goes on from before it looks whether that was enough. With fewer it
/// looks more often, and with more it goes further than it has to.
const AT_ONCE: usize = 64;

/// One link of a route, in the direction travelled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Hop {
    pub(super) from: NodeId,
    pub(super) to: NodeId,
    pub(super) link: LinkId,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Offer {
    pub(super) seller: NodeId,
    /// Pounds per ton for goods, freight, and tariff.
    pub(super) landed: f64,
    pub(super) days: usize,
    place: Place,
}

/// What a market learns when it asks for its cheapest goods.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Answer {
    Offer(Offer),
    /// No offer earns more than this many pounds per ton.
    AtMost(f64),
}

pub(super) struct Suppliers {
    terms: Terms,
    search: Search,
}

impl Suppliers {
    pub(super) fn new(
        defs: &Defs,
        outlook: &Outlook,
        good: GoodId,
        sellers: &[NodeId],
        map: &Map,
    ) -> Self {
        let terms = Terms::new(defs, outlook, good, sellers);
        let mut search = Search::new(map);
        for seller in sellers {
            search.start(map, &terms, *seller);
        }
        search.go_on(map, &terms, usize::MAX);
        Self { terms, search }
    }

    /// Links have room again, and nothing is barred any more. Returns the places where offers may
    /// have become better.
    pub(super) fn reopen(&mut self, map: &Map, links: &[LinkId]) -> Vec<Place> {
        let barred = self.terms.unbar();
        for link in links.iter().chain(&barred) {
            self.search.reopen(map, &self.terms, *link);
        }
        self.search.go_on(map, &self.terms, usize::MAX)
    }

    /// The cheapest goods that a market can get at one of its places. If they earn less than
    /// `least` pounds per ton, the answer may be only how much they earn at most.
    pub(super) fn ask(&mut self, map: &Map, place: Place, least: f64) -> Answer {
        let pays = self.terms.ask(map.standing.spot(place).node);
        loop {
            let floor = self.search.floor();
            match self.best(map, place) {
                Some(offer) if self.search.cost(place) <= floor => return Answer::Offer(offer),
                _ if pays - floor < least => return Answer::AtMost(pays - floor),
                _ => self.search.go_on(map, &self.terms, AT_ONCE),
            };
        }
    }

    /// The cheapest goods from elsewhere at a place, as far as the search has gone.
    pub(super) fn best(&self, map: &Map, place: Place) -> Option<Offer> {
        let (cost, label) = (self.search.cost(place), self.search.label(place));
        let spot = map.standing.spot(place);
        if cost.is_infinite() || label.seller == spot.node {
            return None;
        }
        // Goods that go no further have paid already.
        let unpaid = if spot.may_leave {
            self.terms.duty(map, label.seller, spot.node)
        } else {
            0.0
        };
        Some(Offer {
            seller: label.seller,
            landed: cost + unpaid,
            days: label.days as usize,
            place,
        })
    }

    /// The way that the goods of an offer take. Nothing if something on it has changed since the
    /// offer was found; the market has to ask again.
    pub(super) fn route(&mut self, map: &Map, offer: &Offer) -> Option<Vec<Hop>> {
        let mut place = offer.place;
        let mut route = Vec::new();
        let mut outdated = Vec::new();
        loop {
            let label = self.search.label(place);
            if label.before == place {
                break;
            }
            if self.terms.rate(map, label.link) != label.rate {
                outdated.push(place);
            }
            route.push(Hop {
                from: map.standing.spot(label.before).node,
                to: map.standing.spot(place).node,
                link: label.link,
            });
            place = label.before;
        }
        if !self.terms.sells(offer.seller) {
            outdated.push(place);
        }
        if outdated.is_empty() {
            route.reverse();
            return Some(route);
        }
        self.search.replace(map, &self.terms, outdated);
        None
    }

    /// A seller has nothing left that it can send.
    pub(super) fn sold_out(&mut self, seller: NodeId) {
        self.terms.sold_out(seller);
    }

    /// A link had no room for a cargo of this good on the day it would have entered.
    pub(super) fn bar(&mut self, link: LinkId) {
        self.terms.bar(link);
    }
}
