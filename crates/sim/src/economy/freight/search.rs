//! The cheapest goods that can be had at every place, and how they get there: one search from all
//! sellers at once, which starts at the price that each asks. It can stop anywhere and go on
//! later, and when something becomes dearer, only what depended on it is looked for again.

use std::collections::BinaryHeap;

use defs::{LinkId, NodeId};

use super::standing::{Party, Place, Spot};
use super::terms::{Map, Terms};
use crate::graph::{Exit, Ranked};

/// Where the cheapest goods that can be had at a place come from.
#[derive(Clone, Copy, Debug)]
pub(super) struct Label {
    /// Tariff, in pounds per ton, for goods that may not leave the country again.
    toll: f64,
    /// What the last link cost when this was found. Links only become dearer, so what is found
    /// here is never too dear.
    pub(super) rate: f64,
    pub(super) seller: NodeId,
    origin: Party,
    /// The place it comes from, by `link`. The seller's own place comes from itself.
    pub(super) before: Place,
    pub(super) link: LinkId,
    pub(super) days: u32,
    /// Whether the search has gone on from here. Only then has it found places that come after.
    led_on: bool,
}

const NOTHING: Label = Label {
    toll: 0.0,
    rate: 0.0,
    seller: NodeId(0),
    origin: 0,
    before: Place(0),
    link: LinkId(0),
    days: 0,
    led_on: false,
};

/// The goods at a place, on their way out.
struct Cargo {
    place: Place,
    spot: Spot,
    cost: f64,
    label: Label,
}

pub(super) struct Search {
    /// By place, pounds per ton: what the seller asks, freight, and tariff. Infinite where nothing
    /// gets to.
    cost: Vec<f64>,
    labels: Vec<Label>,
    /// Places that the search has yet to go on from, and others that have changed since.
    frontier: BinaryHeap<Ranked<Place>>,
}

impl Search {
    pub(super) fn new(map: &Map) -> Self {
        Self {
            cost: vec![f64::INFINITY; map.standing.places()],
            labels: vec![NOTHING; map.standing.places()],
            frontier: BinaryHeap::new(),
        }
    }

    pub(super) fn cost(&self, place: Place) -> f64 {
        self.cost[place.0 as usize]
    }

    pub(super) fn label(&self, place: Place) -> &Label {
        &self.labels[place.0 as usize]
    }

    /// Everything that the search still finds costs at least this per ton.
    pub(super) fn floor(&mut self) -> f64 {
        while let Some(Ranked { rank, item }) = self.frontier.peek() {
            let cost = self.cost(*item);
            if cost == -rank && !self.label(*item).led_on {
                return cost;
            }
            self.frontier.pop();
        }
        f64::INFINITY
    }

    /// Go on from the cheapest places that it has not gone on from, at most this many. Returns
    /// them.
    pub(super) fn go_on(&mut self, map: &Map, terms: &Terms, most: usize) -> Vec<Place> {
        let mut reached = Vec::new();
        while reached.len() < most {
            let Some(Ranked { rank, item: place }) = self.frontier.pop() else {
                break;
            };
            if self.label(place).led_on || self.cost(place) != -rank {
                continue;
            }
            self.labels[place.0 as usize].led_on = true;
            let cargo = self.cargo(map, place);
            reached.push(place);
            for exit in map.network.graph.exits(cargo.spot.node) {
                let rate = terms.rate(map, exit.link);
                self.travel(map, terms, &cargo, *exit, rate);
            }
        }
        reached
    }

    pub(super) fn start(&mut self, map: &Map, terms: &Terms, seller: NodeId) {
        let place = map.standing.home(seller);
        let label = Label {
            seller,
            origin: map.standing.holder(seller),
            before: place,
            ..NOTHING
        };
        self.improve(map, terms, place, terms.ask(seller), label);
    }

    /// A link can be used again.
    pub(super) fn reopen(&mut self, map: &Map, terms: &Terms, link: LinkId) {
        let rate = terms.rate(map, link);
        for (from, to) in map.network.ends(link) {
            for place in map.standing.at(from) {
                if self.label(place).led_on {
                    self.travel(map, terms, &self.cargo(map, place), Exit { to, link }, rate);
                }
            }
        }
    }

    /// Something about these places is not true any more. Look for other ways to them, and to
    /// everywhere that is reached through them.
    pub(super) fn replace(&mut self, map: &Map, terms: &Terms, places: Vec<Place>) {
        let lost = self.forget(map, places);
        self.look_around(map, terms, &lost);
    }

    /// Drop some places and everywhere that is reached through them. Returns them all.
    fn forget(&mut self, map: &Map, places: Vec<Place>) -> Vec<Place> {
        let mut open = places;
        let mut lost = Vec::new();
        while let Some(place) = open.pop() {
            if self.cost(place).is_infinite() {
                continue;
            }
            self.cost[place.0 as usize] = f64::INFINITY;
            lost.push(place);
            let label = &mut self.labels[place.0 as usize];
            if std::mem::take(&mut label.led_on) {
                let origin = label.origin;
                open.extend(self.led_to(map, place, origin));
            }
        }
        lost
    }

    /// The neighboring places that goods of an origin have been brought to from here.
    fn led_to<'a>(
        &'a self,
        map: &'a Map,
        place: Place,
        origin: Party,
    ) -> impl Iterator<Item = Place> + 'a {
        let spot = map.standing.spot(place);
        let exits = map.network.graph.exits(spot.node).iter();
        exits.filter_map(move |exit| {
            let next = map.standing.onward(origin, spot, exit.to)?;
            let there = self.label(next);
            let from_here = there.before == place && there.link == exit.link;
            (from_here && self.cost(next).is_finite()).then_some(next)
        })
    }

    /// Reach lost places from the places around them.
    fn look_around(&mut self, map: &Map, terms: &Terms, lost: &[Place]) {
        for place in lost {
            let node = map.standing.spot(*place).node;
            if terms.sells(node) && map.standing.home(node) == *place {
                self.start(map, terms, node);
            }
            for exit in map.network.graph.exits(node) {
                let rate = terms.rate(map, exit.link);
                if rate.is_infinite() {
                    continue;
                }
                let here = Exit {
                    to: node,
                    link: exit.link,
                };
                for near in map.standing.leading_to(*place, exit.to) {
                    if self.cost(near) + rate < self.cost(*place) && self.label(near).led_on {
                        self.travel(map, terms, &self.cargo(map, near), here, rate);
                    }
                }
            }
        }
    }

    fn cargo(&self, map: &Map, place: Place) -> Cargo {
        Cargo {
            place,
            spot: map.standing.spot(place),
            cost: self.cost(place),
            label: *self.label(place),
        }
    }

    /// Take goods to a neighboring node, if they may go there.
    fn travel(&mut self, map: &Map, terms: &Terms, cargo: &Cargo, exit: Exit, rate: f64) {
        let (here, freight) = (&cargo.label, cargo.cost + rate);
        if freight >= terms.limit() {
            return;
        }
        let Some(next) = map.standing.onward(here.origin, cargo.spot, exit.to) else {
            return;
        };
        if freight >= self.cost(next) {
            return;
        }
        // Within a country, goods that have paid once do not get their money back.
        let toll = if map.standing.spot(next).may_leave {
            0.0
        } else {
            here.toll.max(terms.duty(map, here.seller, exit.to))
        };
        let label = Label {
            toll,
            rate,
            seller: here.seller,
            origin: here.origin,
            before: cargo.place,
            link: exit.link,
            days: here.days + map.network.days(exit.link),
            led_on: false,
        };
        self.improve(map, terms, next, freight + (toll - here.toll), label);
    }

    /// Take note of goods that get to a place, if they are the cheapest there. Where others have
    /// been brought to from here is looked for again: what is cheaper here may be dearer behind
    /// the next border, since tariffs depend on the price.
    fn improve(&mut self, map: &Map, terms: &Terms, place: Place, cost: f64, label: Label) {
        if cost >= self.cost(place) || cost >= terms.limit() {
            return;
        }
        self.cost[place.0 as usize] = cost;
        let old = std::mem::replace(&mut self.labels[place.0 as usize], label);
        self.frontier.push(Ranked {
            rank: -cost,
            item: place,
        });
        if old.led_on {
            let next = self.led_to(map, place, old.origin).collect();
            self.replace(map, terms, next);
        }
    }
}
