//! One cargo's way over its links and through its ports: when it is where, how much still fits,
//! and what that costs.

use defs::{Defs, IdVec, LinkId, NodeId};

use super::super::roster::Roster;
use super::links;
use super::routes::Edge;
use crate::state::{Leg, State};

pub(super) struct Passage {
    /// Days from departure to arrival.
    pub(super) days: usize,
    stages: Vec<Stage>,
    calls: Vec<PortCall>,
}

/// The use of one link.
struct Stage {
    link: LinkId,
    /// Days from today until the cargo enters.
    enters: usize,
    capacity: f64,
    /// Tons in the busiest week that includes that day.
    booked: f64,
}

/// Ships loading or landing the cargo.
struct PortCall {
    node: NodeId,
    day: usize,
    /// Tons that still fit in the busiest week that includes that day.
    free: f64,
}

impl Passage {
    pub(super) fn plan(state: &State, defs: &Defs, roster: &Roster, route: &[Edge]) -> Self {
        let (mut stages, mut calls) = (Vec::new(), Vec::new());
        let mut day = 0;
        for edge in route {
            let link = edge.link;
            let enters = day;
            day += links::transit_days(defs, link) as usize;
            stages.push(Stage {
                link,
                enters,
                capacity: links::explain_link_capacity(defs, state, link, None),
                booked: state.links.traffic[link].busiest_week(enters),
            });
            if defs.link_modes[defs.scenario.links[link].mode].sea {
                for (node, day) in [(edge.from, enters), (edge.to, day)] {
                    let capacity = links::berth_capacity(defs, state, roster, node);
                    let free = capacity - state.nodes.berths[node].busiest_week(day);
                    calls.push(PortCall { node, day, free });
                }
            }
        }
        Self {
            days: day,
            stages,
            calls,
        }
    }

    /// Tons that every link, up to `ceiling`, and every port on the way can still take.
    pub(super) fn room(&self, ceiling: f64) -> f64 {
        let on_links = self
            .stages
            .iter()
            .map(|stage| stage.capacity * ceiling - stage.booked);
        let in_ports = self.calls.iter().map(|call| {
            // Changing ships lands the cargo and loads it again.
            let uses = self.calls.iter().filter(|other| other.node == call.node);
            call.free / uses.count() as f64
        });
        on_links.chain(in_ports).fold(f64::INFINITY, f64::min)
    }

    /// Pounds per ton for the whole way once `tons` more are on it.
    pub(super) fn cost(&self, defs: &Defs, tons: f64) -> f64 {
        let costs = self.stages.iter().map(|stage| stage.cost(defs, tons));
        costs.sum()
    }

    /// Book the space, and note what each link earns.
    pub(super) fn reserve(
        &self,
        state: &mut State,
        defs: &Defs,
        tons: f64,
        earned: &mut IdVec<LinkId, f64>,
    ) {
        for stage in &self.stages {
            earned[stage.link] += tons * stage.cost(defs, tons);
            state.links.traffic[stage.link].book(stage.enters, tons);
        }
        for call in &self.calls {
            state.nodes.berths[call.node].book(call.day, tons);
        }
    }

    pub(super) fn legs(&self, today: u64) -> Vec<Leg> {
        let leg = |stage: &Stage| Leg {
            link: stage.link,
            enters: today + stage.enters as u64,
        };
        self.stages.iter().map(leg).collect()
    }
}

impl Stage {
    fn cost(&self, defs: &Defs, tons: f64) -> f64 {
        let load = links::load(self.booked + tons, self.capacity);
        links::cost_at(defs, self.link, load, None)
    }
}
