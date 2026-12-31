//! What sending a ton over each link costs now, and which links have room for more.

use defs::{Defs, Id, IdVec, LinkId, NodeId};

use super::super::roster::Roster;
use super::links::{self, Fare};
use crate::diplomacy::Borders;
use crate::graph::{Exit, Graph};
use crate::state::State;

pub(super) struct Network {
    pub(super) graph: Graph,
    /// Same-host exits per node in the same link order as `graph.exits(node)`.
    domestic_first: Vec<usize>,
    domestic_exits: Vec<Exit>,
    /// Whether a link is of any use this week: somebody works it, it has the ports it needs, and
    /// it does not join enemies.
    serves: IdVec<LinkId, bool>,
    /// Pounds per ton at the load of the last update. Infinite for a link that is full.
    now: IdVec<LinkId, f64>,
    ends: IdVec<LinkId, [NodeId; 2]>,
    /// Days from one end to the other.
    days: IdVec<LinkId, u32>,
    is_sea: IdVec<LinkId, bool>,
    fares: IdVec<LinkId, Fare>,
    /// Tons per week.
    capacity: IdVec<LinkId, f64>,
    berth_capacity: IdVec<NodeId, f64>,
    dues: IdVec<NodeId, f64>,
}

impl Network {
    /// Every link is full until its first update.
    pub(super) fn new(state: &State, defs: &Defs, roster: &Roster, borders: &Borders) -> Self {
        let graph = Graph::new(defs);
        let mut domestic_first = Vec::with_capacity(state.nodes.owner.len() + 1);
        let mut domestic_exits = Vec::new();
        for node in state.nodes.owner.ids() {
            domestic_first.push(domestic_exits.len());
            let host = borders.holder(node);
            for &exit in graph.exits(node) {
                if borders.holder(exit.to) == host {
                    domestic_exits.push(exit);
                }
            }
        }
        domestic_first.push(domestic_exits.len());
        let links = || state.links.level.ids();
        let nodes = || state.nodes.owner.ids();
        let serves = |link: LinkId| {
            let def = &defs.scenario.links[link];
            links::carriers(state, defs, roster, link) > 0.0
                && links::has_ports(defs, state, roster, link)
                && !borders.at_war(borders.holder(def.from), borders.holder(def.to))
        };
        Self {
            graph,
            domestic_first,
            domestic_exits,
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
            is_sea: defs
                .scenario
                .links
                .iter()
                .map(|def| defs.link_modes[def.mode].sea)
                .collect(),
            fares: links().map(|link| Fare::new(defs, state, link)).collect(),
            capacity: links()
                .map(|link| links::explain_link_capacity(defs, state, link, None))
                .collect(),
            berth_capacity: nodes()
                .map(|node| links::berth_capacity(defs, state, roster, node))
                .collect(),
            dues: nodes().map(|node| links::dues_at(state, node)).collect(),
        }
    }

    pub(super) fn domestic_exits(&self, node: NodeId) -> &[Exit] {
        &self.domestic_exits
            [self.domestic_first[node.index()]..self.domestic_first[node.index() + 1]]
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

    pub(super) fn is_sea(&self, link: LinkId) -> bool {
        self.is_sea[link]
    }

    pub(super) fn fare(&self, link: LinkId) -> Fare {
        self.fares[link]
    }

    pub(super) fn capacity(&self, link: LinkId) -> f64 {
        self.capacity[link]
    }

    pub(super) fn berth_capacity(&self, node: NodeId) -> f64 {
        self.berth_capacity[node]
    }

    pub(super) fn dues(&self, node: NodeId) -> f64 {
        self.dues[node]
    }
}
