//! Tells every market its cheapest suppliers of one good, and the ways from there.

use defs::{Defs, GoodId, LinkId, NodeId};

use super::outlook::Outlook;
use super::search::Search;
use super::standing::{Place, Standing};
use super::terms::{Map, Terms};

/// Places that the search goes on from before it looks whether that was enough. With fewer it
/// looks more often, and with more it goes further than it has to.
const AT_ONCE: usize = 256;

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
    standing: Standing,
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
        limit: f64,
    ) -> Self {
        let mut active = vec![false; Standing::party_count(&map.borders)];
        for &seller in sellers {
            active[usize::from(Standing::holder_of(&map.borders, seller))] = true;
        }
        let standing = Standing::for_origins(&map.borders, &active);
        let terms = Terms::new(defs, outlook, good, sellers, map, limit);
        let mut search = Search::new(&standing);
        for &seller in sellers {
            search.start(map, &standing, &terms, seller);
        }
        search.go_on(map, &standing, &terms, usize::MAX, None);
        Self {
            standing,
            terms,
            search,
        }
    }

    pub(super) fn standing(&self) -> &Standing {
        &self.standing
    }

    /// Links have room again, and nothing is barred any more. Returns the places where offers may
    /// have become better.
    pub(super) fn reopen(&mut self, map: &Map, links: &[LinkId]) -> Vec<Place> {
        let barred = self.terms.unbar();
        for link in links.iter().chain(&barred) {
            self.search.reopen(map, &self.standing, &self.terms, *link);
        }
        let mut reached = Vec::new();
        self.search.go_on(
            map,
            &self.standing,
            &self.terms,
            usize::MAX,
            Some(&mut reached),
        );
        reached
    }

    /// The cheapest goods that a market can get at one of its places. If they earn less than
    /// `least` pounds per ton, the answer may be only how much they earn at most.
    pub(super) fn ask(&mut self, map: &Map, place: Place, least: f64) -> Answer {
        let pays = self.terms.ask(self.standing.node_of(place));
        loop {
            let floor = self.search.floor();
            match self.best(map, place) {
                Some(offer) if self.search.cost(place) <= floor => return Answer::Offer(offer),
                _ if pays - floor < least => return Answer::AtMost(pays - floor),
                _ => self
                    .search
                    .go_on(map, &self.standing, &self.terms, AT_ONCE, None),
            };
        }
    }

    /// The cheapest goods from elsewhere at a place, as far as the search has gone.
    fn best(&self, map: &Map, place: Place) -> Option<Offer> {
        let (cost, label) = (self.search.cost(place), self.search.label(place));
        let node = self.standing.node_of(place);
        if cost.is_infinite() || label.seller == node {
            return None;
        }
        // Goods that go no further have paid already.
        let unpaid = if self.standing.may_leave(place) {
            self.terms.duty(map, label.seller, node)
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
            let parent = self.search.parent(place);
            if parent == place {
                break;
            }
            let label = self.search.label(place);
            if self.terms.rate(map, label.link) != label.rate {
                outdated.push(place);
            }
            route.push(Hop {
                from: self.standing.node_of(parent),
                to: self.standing.node_of(place),
                link: label.link,
            });
            place = parent;
        }
        if !self.terms.sells(offer.seller) {
            outdated.push(place);
        }
        if outdated.is_empty() {
            route.reverse();
            return Some(route);
        }
        self.search
            .replace(map, &self.standing, &self.terms, &outdated);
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
