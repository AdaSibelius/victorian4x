//! Who is where, looked up once per cadence instead of searched for by every system.

use std::collections::BTreeMap;

use defs::{BuildingId, BuildingTypeId, IdVec, NodeId, PopId, ProfessionId};

use crate::state::State;

pub(crate) struct Roster {
    pub(crate) buildings: IdVec<NodeId, Vec<BuildingId>>,
    pub(crate) pops: IdVec<NodeId, Vec<PopId>>,
    /// Free people.
    pub(crate) pop_of: BTreeMap<(NodeId, ProfessionId), PopId>,
    /// People held in slavery.
    pub(crate) enslaved_of: BTreeMap<(NodeId, ProfessionId), PopId>,
}

impl Roster {
    pub(crate) fn new(state: &State) -> Self {
        let mut roster = Self {
            buildings: state.nodes.owner.iter().map(|_| Vec::new()).collect(),
            pops: state.nodes.owner.iter().map(|_| Vec::new()).collect(),
            pop_of: BTreeMap::new(),
            enslaved_of: BTreeMap::new(),
        };
        for id in state.buildings.node.ids() {
            roster.buildings[state.buildings.node[id]].push(id);
        }
        for id in state.pops.node.ids() {
            let trade = (state.pops.node[id], state.pops.profession[id]);
            // Slavery that ended leaves a pop without anyone in it.
            if state.pops.size[id] > 0.0 {
                roster.pops[trade.0].push(id);
            }
            if !state.pops.enslaved[id] {
                roster.pop_of.insert(trade, id);
            } else if state.pops.size[id] > 0.0 {
                roster.enslaved_of.insert(trade, id);
            }
        }
        roster
    }

    /// Free and enslaved people of a trade, who are asked for the same jobs.
    pub(super) fn of_trade(&self, trade: (NodeId, ProfessionId)) -> [Option<PopId>; 2] {
        [&self.pop_of, &self.enslaved_of].map(|pops| pops.get(&trade).copied())
    }

    pub(crate) fn building_at(
        &self,
        state: &State,
        node: NodeId,
        building_type: BuildingTypeId,
    ) -> Option<BuildingId> {
        self.buildings[node]
            .iter()
            .copied()
            .find(|id| state.buildings.building_type[*id] == building_type)
    }
}
