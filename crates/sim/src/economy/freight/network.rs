//! What sending a ton over each link costs now, and which links have room for more.

use defs::{Defs, IdVec, LinkId};

use super::super::roster::Roster;
use super::links;
use crate::diplomacy::Borders;
use crate::graph::Graph;
use crate::state::State;

pub(super) struct Network {
    pub(super) graph: Graph,
    /// Pounds per ton, or nothing for a link that is of no use this week, however empty: nobody
    /// works it, it lacks a port, or it joins enemies.
    normal: IdVec<LinkId, Option<f64>>,
    /// Tons per week.
    capacity: IdVec<LinkId, f64>,
    /// Pounds per ton at the load of the last update. `None` for a link that is full.
    now: IdVec<LinkId, Option<f64>>,
}

impl Network {
    /// Every link is full until its first update.
    pub(super) fn new(state: &State, defs: &Defs, roster: &Roster, borders: &Borders) -> Self {
        let links = || state.links.level.ids();
        let serves = |link: LinkId| {
            let def = &defs.scenario.links[link];
            links::carriers(state, defs, roster, link) > 0.0
                && links::has_ports(defs, state, roster, link)
                && borders.may_trade(def.from, def.to)
        };
        Self {
            graph: Graph::new(defs),
            normal: links()
                .map(|link| serves(link).then(|| links::normal_cost(defs, link)))
                .collect(),
            capacity: links()
                .map(|link| links::explain_link_capacity(defs, state, link, None))
                .collect(),
            now: links().map(|_| None).collect(),
        }
    }

    /// Take note of the traffic on some links. Those as full as `ceiling` count as closed.
    pub(super) fn update(
        &mut self,
        state: &State,
        defs: &Defs,
        ceiling: f64,
        changed: impl IntoIterator<Item = LinkId>,
    ) {
        for link in changed {
            let capacity = self.capacity[link];
            let tons = state.links.traffic[link].this_week();
            let room = capacity * ceiling - tons;
            let open =
                self.normal[link].filter(|_| room >= defs.economy.freight.smallest_shipment);
            let load = links::load(tons, capacity);
            self.now[link] = open.map(|_| links::cost_at(defs, link, load, None));
        }
    }

    /// The least that a ton ever costs on a link. `None` when it is of no use.
    pub(super) fn normal(&self, link: LinkId) -> Option<f64> {
        self.normal[link]
    }

    pub(super) fn now(&self, link: LinkId) -> Option<f64> {
        self.now[link]
    }
}
