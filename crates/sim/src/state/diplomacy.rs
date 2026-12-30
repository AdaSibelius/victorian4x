//! Agreements and wars between countries, and who controls what because of them.

use std::collections::{BTreeMap, BTreeSet};

use defs::{
    Bargain, Claim, CountryId, Demand, Demands, FrontId, IdVec, LinkId, NodeId, Pact, TreatyId,
    TreatyPhase, TreatyTerms, WarId, WarPhase,
};
use serde::{Deserialize, Serialize};

use super::State;

/// Treaties, wars, and fronts that are over stay in place, so that IDs keep their meaning.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Diplomacy {
    pub treaties: IdVec<TreatyId, Treaty>,
    /// Points of relations that past deeds cost two countries. The one with the lower ID comes
    /// first.
    pub grudges: BTreeMap<(CountryId, CountryId), f64>,
    /// How much a country wanted a pact when its last offer to another was refused or left
    /// without an answer: who offered it, to whom, and what.
    pub refused: BTreeMap<(CountryId, CountryId, Pact), f64>,
    pub wars: IdVec<WarId, War>,
    pub fronts: IdVec<FrontId, Front>,
    /// Frontiers that a partition in force leaves to one of the two who signed it.
    pub partitions: BTreeMap<(TreatyId, NodeId), CountryId>,
    /// Great powers that both build ships against each other this month. The one with the lower ID
    /// comes first.
    pub naval_races: BTreeSet<(CountryId, CountryId)>,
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

/// A diplomatic play, and the war it leads to unless one side gives in.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct War {
    /// Who made the demands, and who they were made of.
    pub sides: [Side; 2],
    pub phase: WarPhase,
    /// What the leaders signed at a conference, while its members are asked.
    pub deal: Option<Deal>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Side {
    /// The first one leads, and signs the peace for all.
    pub members: Vec<CountryId>,
    /// What it demands of the other side, and what a war would be about.
    pub claims: Vec<Claim>,
    /// Allies who were called for help and have not answered.
    pub called: BTreeSet<CountryId>,
    /// Sum of the shares of all its forces that it lost in each battle.
    pub losses: f64,
    /// Days of its whole sea trade that the enemy stopped.
    pub trade_stopped: f64,
    /// What it would settle for, before a war at a conference and in one as a peace.
    pub offer: Option<Bargain>,
}

/// A bargain between two leaders that waits for the members who pay for it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Deal {
    /// What each side gets.
    pub gains: [Demands; 2],
    /// The day on which silence counts as a refusal.
    pub until: u64,
    pub waiting: BTreeSet<CountryId>,
    pub refused: BTreeSet<CountryId>,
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
    pub(crate) fn led_by(country: CountryId) -> Self {
        Self {
            members: vec![country],
            claims: Vec::new(),
            called: BTreeSet::new(),
            losses: 0.0,
            trade_stopped: 0.0,
            offer: None,
        }
    }

    pub fn leader(&self) -> CountryId {
        self.members[0]
    }

    /// Everything it demands, whoever does.
    pub fn demands(&self) -> Demands {
        let demands: Vec<Demand> = self.claims.iter().map(|claim| claim.demand).collect();
        Demands::new(&demands).expect("I2: no side has more claims than fit")
    }

    /// Who gets what is demanded: whoever demanded it before the war, or else the leader.
    pub(crate) fn claimant(&self, demand: Demand) -> CountryId {
        let mut claims = self.claims.iter();
        let claim = claims.find(|claim| claim.demand == demand);
        claim.map_or(self.leader(), |claim| claim.by)
    }
}

impl War {
    pub(crate) fn opposes(&self, a: CountryId, b: CountryId) -> bool {
        let sides = [a, b].map(|country| self.side_of(country));
        matches!(sides, [Some(a), Some(b)] if a != b)
    }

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

    /// The partition that leaves a frontier to someone else than `country`, which signed it too.
    pub fn reserved_from(&self, node: NodeId, country: CountryId) -> Option<TreatyId> {
        let partitions = self.in_force().filter(|(_, treaty)| {
            treaty.terms == TreatyTerms::Pact(Pact::Partition)
                && treaty.countries.contains(&country)
        });
        let mut ids = partitions.map(|(id, _)| id);
        ids.find(|id| {
            let left_to = self.partitions.get(&(*id, node));
            left_to.is_some_and(|other| *other != country)
        })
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
        self.fought().find(|war| self.wars[*war].opposes(a, b))
    }

    /// The play or war that two countries are on opposite sides of.
    pub(crate) fn conflict_between(&self, a: CountryId, b: CountryId) -> Option<WarId> {
        let open = |war: &WarId| self.wars[*war].phase != WarPhase::Over;
        let mut wars = self.wars.ids().filter(open);
        wars.find(|war| self.wars[*war].opposes(a, b))
    }

    /// Conflicts that have not come to war yet.
    pub(crate) fn plays(&self) -> impl Iterator<Item = WarId> + '_ {
        let play = |war: &WarId| self.wars[*war].phase.war_on().is_some();
        self.wars.ids().filter(play)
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
