//! Who is where, looked up once per cadence instead of searched for by every system.

use std::collections::BTreeMap;

use defs::{BuildingId, IdVec, NodeId, PopId, ProfessionId};

use crate::state::State;

pub(super) struct Roster {
    pub(super) buildings: IdVec<NodeId, Vec<BuildingId>>,
    pub(super) pops: IdVec<NodeId, Vec<PopId>>,
    pub(super) pop_of: BTreeMap<(NodeId, ProfessionId), PopId>,
}

impl Roster {
    pub(super) fn new(state: &State) -> Self {
        let mut roster = Self {
            buildings: state.nodes.owner.iter().map(|_| Vec::new()).collect(),
            pops: state.nodes.owner.iter().map(|_| Vec::new()).collect(),
            pop_of: BTreeMap::new(),
        };
        for id in state.buildings.node.ids() {
            roster.buildings[state.buildings.node[id]].push(id);
        }
        for id in state.pops.node.ids() {
            let node = state.pops.node[id];
            roster.pops[node].push(id);
            roster.pop_of.insert((node, state.pops.profession[id]), id);
        }
        roster
    }
}
