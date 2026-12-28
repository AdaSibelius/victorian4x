//! Agreements and wars between countries, and who controls what because of them.

use std::collections::BTreeMap;

use defs::{CountryId, Demands, FrontId, IdVec, LinkId, NodeId, Pact, TreatyId, WarId};
use serde::{Deserialize, Serialize};

use super::State;

/// Treaties, wars, and fronts that are over stay in place, so that IDs keep their meaning.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Diplomacy {
    pub treaties: IdVec<TreatyId, Treaty>,
    /// Points of relations that past deeds cost two countries. The one with the lower ID comes
    /// first.
    pub grudges: BTreeMap<(CountryId, CountryId), f64>,
    pub wars: IdVec<WarId, War>,
    pub fronts: IdVec<FrontId, Front>,
    /// Nodes that an army holds against their owner, and the country it belongs to.
    pub occupied: BTreeMap<NodeId, CountryId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Treaty {
    pub terms: TreatyTerms,
    /// Who proposed a pact or won a right, and the other side.
    pub countries: [CountryId; 2],
    pub phase: TreatyPhase,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TreatyTerms {
    Pact(Pact),
    /// At a node of the second country.
    TreatyPort(NodeId),
    /// The second country pays the first.
    Reparations,
    /// Neither side may make demands of the other.
    Truce,
}

/// Days are `days_elapsed`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TreatyPhase {
    /// Lapses on the day `until`.
    Proposed {
        until: u64,
    },
    /// Without a day, until someone ends it.
    InForce {
        until: Option<u64>,
    },
    Over,
}

/// A diplomatic play, and the war it leads to unless one side gives in.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct War {
    /// Who made the demands, and who they were made of.
    pub sides: [Side; 2],
    pub demands: Demands,
    pub phase: WarPhase,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Side {
    /// The first one leads, and signs the peace for all.
    pub members: Vec<CountryId>,
    /// Sum of the shares of all its forces that it lost in each battle.
    pub losses: f64,
    /// Days of its whole sea trade that the enemy stopped.
    pub trade_stopped: f64,
    /// What it demands for peace.
    pub offer: Option<Demands>,
}

/// Days are `days_elapsed`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WarPhase {
    Play { war_on: u64 },
    Fought { since: u64 },
    Over,
}

/// Two nodes under opposite sides, and the way between them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Front {
    pub war: WarId,
    pub link: LinkId,
    /// Under the side that made the demands, and under the other one.
    pub ends: [NodeId; 2],
    /// From -1, where the first of these nodes falls, to 1, where the second one does.
    pub position: f64,
    pub open: bool,
}

/// The part a country has in a play or war.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Role {
    pub war: WarId,
    /// 0 for those who made the demands, 1 for the others.
    pub side: usize,
}

impl Side {
    pub fn leader(&self) -> CountryId {
        self.members[0]
    }
}

impl War {
    /// `None` for a country that has no part in it.
    pub fn side_of(&self, country: CountryId) -> Option<usize> {
        self.sides
            .iter()
            .position(|side| side.members.contains(&country))
    }
}

impl Treaty {
    pub fn is_in_force(&self) -> bool {
        matches!(self.phase, TreatyPhase::InForce { .. })
    }

    /// Whether it is between these two, in either order.
    pub fn binds(&self, a: CountryId, b: CountryId) -> bool {
        self.countries == [a, b] || self.countries == [b, a]
    }
}

impl Diplomacy {
    pub fn in_force(&self) -> impl Iterator<Item = (TreatyId, &Treaty)> {
        let treaties = self.treaties.ids().map(|id| (id, &self.treaties[id]));
        treaties.filter(|(_, treaty)| treaty.is_in_force())
    }

    pub fn pact(&self, a: CountryId, b: CountryId, pact: Pact) -> Option<TreatyId> {
        let mut treaties = self.in_force();
        let found = treaties.find(|(_, t)| t.terms == TreatyTerms::Pact(pact) && t.binds(a, b));
        found.map(|(id, _)| id)
    }

    /// The play or war that a country has a part in. There is never more than one.
    pub fn role_of(&self, country: CountryId) -> Option<Role> {
        self.wars.ids().find_map(|id| {
            let war = &self.wars[id];
            let side = war.side_of(country).filter(|_| war.phase != WarPhase::Over);
            side.map(|side| Role { war: id, side })
        })
    }

    /// Wars that are being fought now.
    pub(crate) fn fought(&self) -> impl Iterator<Item = WarId> + '_ {
        let fought = |war: &WarId| matches!(self.wars[*war].phase, WarPhase::Fought { .. });
        self.wars.ids().filter(fought)
    }

    /// The war between two countries, if they fight on opposite sides of one.
    pub(crate) fn war_between(&self, a: CountryId, b: CountryId) -> Option<WarId> {
        self.fought().find(|war| {
            let sides = [a, b].map(|country| self.wars[*war].side_of(country));
            matches!(sides, [Some(a), Some(b)] if a != b)
        })
    }
}

impl State {
    /// Whose forces control a node: its owner's, or those of an occupier.
    pub fn holder(&self, node: NodeId) -> Option<CountryId> {
        let occupier = self.diplomacy.occupied.get(&node).copied();
        occupier.or(self.nodes.owner[node])
    }

    /// The owner of a node, unless it is occupied: then no state taxes, builds, or employs
    /// anyone there, as on a frontier.
    pub fn governor(&self, node: NodeId) -> Option<CountryId> {
        let owner = self.nodes.owner[node];
        owner.filter(|_| !self.diplomacy.occupied.contains_key(&node))
    }
}
