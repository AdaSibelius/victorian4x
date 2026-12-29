//! What sending a ton over each link costs now, and which links have room for more.

use defs::{Defs, IdVec, LinkId, NodeId};

use super::super::roster::Roster;
use super::links::{self, Fare};
use crate::diplomacy::Borders;
use crate::graph::Graph;
use crate::state::State;

pub(super) struct Network {
    pub(super) graph: Graph,
    /// Whether a link is of any use this week: somebody works it, it has the ports it needs, and
    /// it does not join enemies.
    serves: IdVec<LinkId, bool>,
    /// Pounds per ton at the load of the last update. Infinite for a link that is full.
    now: IdVec<LinkId, f64>,
    ends: IdVec<LinkId, [NodeId; 2]>,
    /// Days from one end to the other.
    days: IdVec<LinkId, u32>,
    fares: IdVec<LinkId, Fare>,
    /// Tons per week.
    capacity: IdVec<LinkId, f64>,
}

impl Network {
    /// Every link is full until its first update.
    pub(super) fn new(state: &State, defs: &Defs, roster: &Roster, borders: &Borders) -> Self {
        let links = || state.links.level.ids();
        let serves = |link: LinkId| {
            let def = &defs.scenario.links[link];
            links::carriers(state, defs, roster, link) > 0.0
                && links::has_ports(defs, state, roster, link)
                && !borders.at_war(borders.holder(def.from), borders.holder(def.to))
        };
        Self {
            graph: Graph::new(defs),
            serves: links().map(serves).collect(),
            now: links().map(|_| f64::INFINITY).collect(),
            ends: defs
                .scenario
                .links
                .iter()
                .map(|def| [def.from, def.to])
                .collect(),
            days: links()
                .map(|link| links::transit_days(defs, link))
                .collect(),
            fares: links().map(|link| Fare::new(defs, state, link)).collect(),
            capacity: links()
                .map(|link| links::explain_link_capacity(defs, state, link, None))
                .collect(),
        }
    }

    /// Take note of the traffic on some links. Those as full as `ceiling` count as closed. Returns
    /// those that are not any more.
    pub(super) fn update(
        &mut self,
        state: &State,
        defs: &Defs,
        ceiling: f64,
        changed: impl IntoIterator<Item = LinkId>,
    ) -> Vec<LinkId> {
        let mut reopened = Vec::new();
        for link in changed {
            if !self.serves[link] {
                continue;
            }
            let capacity = self.capacity[link];
            let tons = state.links.traffic[link].this_week();
            let open = capacity * ceiling - tons >= defs.economy.freight.smallest_shipment;
            if open && self.now[link].is_infinite() {
                reopened.push(link);
            }
            self.now[link] = if open {
                self.fares[link].at(defs, links::load(tons, capacity), None)
            } else {
                f64::INFINITY
            };
        }
        reopened
    }

    /// Pounds per ton. Infinite for a link that cannot be used.
    pub(super) fn now(&self, link: LinkId) -> f64 {
        self.now[link]
    }

    /// In both directions.
    pub(super) fn ends(&self, link: LinkId) -> [(NodeId, NodeId); 2] {
        let [a, b] = self.ends[link];
        [(a, b), (b, a)]
    }

    pub(super) fn days(&self, link: LinkId) -> u32 {
        self.days[link]
    }
}
