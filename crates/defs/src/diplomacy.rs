//! What countries agree on, what they demand of each other, and what they send their forces to do
//! about it.

use serde::{Deserialize, Serialize};

use crate::{CountryId, FrontId, LinkId, NodeId};

/// An agreement that two countries make of their own free will. Saves store the variant's
/// position.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Pact {
    /// Each charges the other less than the tariffs it has set.
    Trade,
    /// Each lets the other's goods pass through, its armies march, and its fleets call and coal.
    Transit,
    /// Each stands by the other when a third country makes demands.
    Defense,
    /// Each also backs the demands that the other makes.
    Alliance,
    /// The first, a great power, stands by the second when a third country makes demands. Its goods
    /// and forces pass through there, and it pays lower tariffs.
    Protection,
    /// Neither charges the other anything, goods pass through both, and the second charges others
    /// what the first does.
    CustomsUnion,
    /// Each leaves the free frontiers that are nearer to the other alone.
    Partition,
}

impl Pact {
    pub const ALL: [Self; 7] = [
        Self::Trade,
        Self::Transit,
        Self::Defense,
        Self::Alliance,
        Self::Protection,
        Self::CustomsUnion,
        Self::Partition,
    ];

    /// Whether the first country leads the second, and the two are not equals.
    pub fn has_leader(self) -> bool {
        matches!(self, Self::Protection | Self::CustomsUnion)
    }
}

/// Something that one country wants from another. Saves store the variant's position.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Demand {
    /// The node, with everyone and everything in it.
    Cession(NodeId),
    /// Trade without tariffs at a port, which also receives the fleets of the other country.
    TreatyPort(NodeId),
    /// A part of the income tax, for some years.
    Reparations,
    /// The tariffs of a country that no longer pays its lenders, until they have their money back.
    DebtService,
}

impl Demand {
    pub fn node(self) -> Option<NodeId> {
        match self {
            Self::Cession(node) | Self::TreatyPort(node) => Some(node),
            Self::Reparations | Self::DebtService => None,
        }
    }
}

/// Everything demanded at once. Of a fixed size, like [`crate::Parts`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Demands {
    slots: [Option<Demand>; Self::MOST],
}

impl Demands {
    pub const MOST: usize = 4;

    /// `None` when there are more than [`Demands::MOST`]. Whether they can be met is for the
    /// simulation to say.
    pub fn new(demands: &[Demand]) -> Option<Self> {
        let mut slots = [None; Self::MOST];
        for (at, demand) in demands.iter().enumerate() {
            *slots.get_mut(at)? = Some(*demand);
        }
        Some(Self { slots })
    }

    pub fn iter(&self) -> impl Iterator<Item = Demand> + '_ {
        self.slots.iter().flatten().copied()
    }

    pub fn contains(&self, demand: Demand) -> bool {
        self.iter().any(|other| other == demand)
    }

    pub fn is_empty(&self) -> bool {
        self.iter().next().is_none()
    }
}

/// What a side in a conflict asks of the other, and what it would grant in return.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bargain {
    pub asks: Demands,
    pub grants: Demands,
}

impl Bargain {
    /// What each side gets, when the one at place `by` offers this.
    pub fn gains(&self, by: usize) -> [Demands; 2] {
        match by {
            0 => [self.asks, self.grants],
            _ => [self.grants, self.asks],
        }
    }
}

/// A demand, and the country that makes it. A side has no more of them than fit into [`Demands`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claim {
    pub by: CountryId,
    pub demand: Demand,
}

/// What a treaty is about. Saves store the variant's position.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TreatyTerms {
    Pact(Pact),
    /// At a node of the second country.
    TreatyPort(NodeId),
    /// The second country pays the first.
    Reparations,
    /// Neither side may make demands of the other.
    Truce,
    /// The tariffs of the second country pay what it owes to people of the first.
    DebtService,
}

/// Days are counted from the start of the campaign.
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

/// Days are counted from the start of the campaign.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WarPhase {
    /// Demands were made. It comes to war on the day `war_on` unless one side gives in.
    Play {
        war_on: u64,
    },
    Fought {
        since: u64,
    },
    Over,
    /// The leaders meet, and may agree on any mix of the demands of both sides before `war_on`.
    Conference {
        war_on: u64,
    },
}

impl WarPhase {
    /// The day on which it comes to war, while it can still be avoided.
    pub fn war_on(self) -> Option<u64> {
        match self {
            Self::Play { war_on } | Self::Conference { war_on } => Some(war_on),
            Self::Fought { .. } | Self::Over => None,
        }
    }
}

/// What a fleet or army does where it is. Saves store the variant's position.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mission {
    /// An army attacks along a front that starts where it stands.
    Front(FrontId),
    /// A fleet fights for a sea lane and, in war, closes it to the enemy. It returns to its port
    /// for supplies.
    SeaLane(LinkId),
}
