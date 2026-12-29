//! Who and what is at a node or in a country, found by a look at everyone.

use defs::{BuildingId, CountryId, NodeId, PopId};

use super::State;

impl State {
    pub(crate) fn buildings_at(&self, node: NodeId) -> impl Iterator<Item = BuildingId> + '_ {
        let ids = self.buildings.node.ids();
        ids.filter(move |id| self.buildings.node[*id] == node)
    }

    pub(crate) fn pops_at(&self, node: NodeId) -> impl Iterator<Item = PopId> + '_ {
        let ids = self.pops.node.ids();
        ids.filter(move |id| self.pops.node[*id] == node)
    }

    /// Pops at the nodes that a country owns, occupied ones included.
    pub(crate) fn citizens(&self, country: CountryId) -> impl Iterator<Item = PopId> + '_ {
        let ids = self.pops.node.ids();
        ids.filter(move |id| self.nodes.owner[self.pops.node[*id]] == Some(country))
    }
}
