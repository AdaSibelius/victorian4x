//! The cheapest goods that can be had at every place, and how they get there: one search from all
//! sellers at once, which starts at the price that each asks. It can stop anywhere and go on
//! later, and when something becomes dearer, only what depended on it is looked for again.

mod repair;

use defs::{LinkId, NodeId};

use super::frontier::Frontier;
use super::standing::{Party, Place, Standing};
use super::terms::{Map, Terms};
use crate::graph::Exit;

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

struct Cargo {
    place: Place,
    host: Party,
    may_leave: bool,
    cost: f64,
    label: Label,
}

pub(super) struct Search {
    /// By place, pounds per ton: what the seller asks, freight, and tariff. Infinite where nothing
    /// gets to.
    cost: Vec<f64>,
    /// Whether the search has gone on from each place.
    led_on: Vec<bool>,
    /// Previous place along the route, or itself at a seller's home, or `Place::NONE`.
    parent: Vec<Place>,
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
            parent: vec![Place::NONE; places],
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
        self.parent[place.0 as usize]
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
            let cargo = self.cargo(standing, place);
            let node = standing.node_of(place);
            let exits = if cargo.may_leave {
                map.network.graph.exits(node)
            } else {
                map.network.domestic_exits(node)
            };
            for exit in exits {
                let rate = terms.rate(map, exit.link);
                self.travel(map, standing, terms, &cargo, *exit, rate);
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

    /// A link can be used again.
    pub(super) fn reopen(&mut self, map: &Map, standing: &Standing, terms: &Terms, link: LinkId) {
        let rate = terms.rate(map, link);
        for (from, to) in map.network.ends(link) {
            let domestic = standing.holder(from) == standing.holder(to);
            for place in standing.at(from) {
                let idx = place.0 as usize;
                if self.led_on[idx] && (domestic || standing.may_leave(place)) {
                    let cargo = self.cargo(standing, place);
                    self.travel(map, standing, terms, &cargo, Exit { to, link }, rate);
                }
            }
        }
    }

    fn cargo(&self, standing: &Standing, place: Place) -> Cargo {
        let idx = place.0 as usize;
        let node = standing.node_of(place);
        Cargo {
            place,
            host: standing.holder(node),
            may_leave: standing.may_leave(place),
            cost: self.cost[idx],
            label: self.labels[idx],
        }
    }

    /// Take goods to a neighboring node, if they may go there.
    fn travel(
        &mut self,
        map: &Map,
        standing: &Standing,
        terms: &Terms,
        cargo: &Cargo,
        exit: Exit,
        rate: f64,
    ) {
        let freight = cargo.cost + rate;
        if freight >= terms.limit() {
            return;
        }
        let Some(next) = standing.onward(cargo.label.origin, cargo.host, cargo.may_leave, exit.to)
        else {
            return;
        };
        if freight >= self.cost[next.0 as usize] {
            return;
        }
        let (cost, label) = step_cost(
            map,
            terms,
            &cargo.label,
            freight,
            (exit.to, standing.may_leave(next)),
            (exit.link, rate),
        );
        self.improve(map, standing, terms, (next, cargo.place), cost, label);
    }

    /// Take note of goods that get to a place, if they are the cheapest there. Where others have
    /// been brought to from here is looked for again: what is cheaper here may be dearer behind
    /// the next border, since tariffs depend on the price.
    fn improve(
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
        self.parent[idx] = parent;
        let old_origin = std::mem::replace(&mut self.labels[idx], label).origin;
        self.frontier.push_or_decrease(place, cost);
        if std::mem::take(&mut self.led_on[idx]) {
            self.open.clear();
            self.lost.clear();
            self.push_children(map, standing, place, old_origin);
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
