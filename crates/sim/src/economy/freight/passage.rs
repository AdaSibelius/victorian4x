//! One cargo's way over its links and through its ports: when it is where, how much still fits,
//! and what that costs.

use defs::{Defs, IdVec, LinkId, NodeId, Posting};

use super::super::roster::Roster;
use super::links::{self, Fare};
use super::suppliers::Hop;
use super::Takings;
use crate::state::{Leg, Source, State};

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
    fare: Fare,
}

/// Ships loading or landing the cargo.
struct PortCall {
    node: NodeId,
    link: LinkId,
    day: usize,
    /// Tons that still fit in the busiest week that includes that day.
    free: f64,
}

impl Passage {
    pub(super) fn plan(state: &State, defs: &Defs, roster: &Roster, route: &[Hop]) -> Self {
        let (mut stages, mut calls) = (Vec::new(), Vec::new());
        let mut day = 0;
        for hop in route {
            let link = hop.link;
            let enters = day;
            day += links::transit_days(defs, link) as usize;
            stages.push(Stage {
                link,
                enters,
                capacity: links::explain_link_capacity(defs, state, link, None),
                booked: state.links.traffic[link].busiest_week(enters),
                fare: Fare::new(defs, state, link),
            });
            if defs.link_modes[defs.scenario.links[link].mode].sea {
                for (node, day) in [(hop.from, enters), (hop.to, day)] {
                    let capacity = links::berth_capacity(defs, state, roster, node);
                    let free = capacity - state.nodes.berths[node].busiest_week(day);
                    calls.push(PortCall {
                        node,
                        link,
                        day,
                        free,
                    });
                }
            }
        }
        Self {
            days: day,
            stages,
            calls,
        }
    }

    /// Tons that every link, up to `ceiling`, and every port on the way can still take, and the
    /// link that is or leads to the narrowest of them.
    pub(super) fn room(&self, ceiling: f64) -> Option<(f64, LinkId)> {
        let on_links = self.stages.iter().map(|stage| {
            let room = stage.capacity * ceiling - stage.booked;
            (room, stage.link)
        });
        let in_ports = self.calls.iter().map(|call| {
            // Changing ships lands the cargo and loads it again.
            let uses = self.calls.iter().filter(|other| other.node == call.node);
            (call.free / uses.count() as f64, call.link)
        });
        let narrowest = |a: &(f64, LinkId), b: &(f64, LinkId)| a.0.total_cmp(&b.0);
        on_links.chain(in_ports).min_by(narrowest)
    }

    /// Pounds per ton for the whole way once `tons` more are on it.
    pub(super) fn cost(&self, defs: &Defs, tons: f64) -> f64 {
        let costs = self.stages.iter().map(|stage| stage.cost(defs, tons));
        costs.sum()
    }

    /// Book the space, note what each link takes in, and pay the dues to the states of the ports.
    pub(super) fn reserve(
        &self,
        state: &mut State,
        defs: &Defs,
        tons: f64,
        takings: &mut IdVec<LinkId, Takings>,
    ) {
        for stage in &self.stages {
            let fare = stage.fare.way();
            let surcharge = stage.cost(defs, tons) - stage.fare.dues() - fare;
            let taken = &mut takings[stage.link];
            taken.tons += tons;
            taken.fares += tons * fare;
            taken.surcharges += tons * surcharge;
            state.links.traffic[stage.link].book(stage.enters, tons);
        }
        for call in &self.calls {
            state.nodes.berths[call.node].book(call.day, tons);
            let dues = tons * links::dues_at(state, call.node);
            if let (Some(country), true) = (state.governor(call.node), dues > 0.0) {
                let source = Source::Node(call.node);
                state
                    .countries
                    .post(country, Posting::PortDues, source, dues);
            }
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
        self.fare.at(defs, load, None)
    }
}
