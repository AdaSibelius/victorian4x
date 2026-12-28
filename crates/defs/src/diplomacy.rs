//! What countries agree on, what they demand of each other, and what they send their forces to do
//! about it.

use serde::{Deserialize, Serialize};

use crate::{FrontId, LinkId, NodeId};

/// An agreement that two countries make of their own free will. Saves store the variant's
/// position.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Pact {
    /// Each charges the other less than the tariffs it has set.
    Trade,
    /// Each lets the other's goods pass through, its armies march, and its fleets call and coal.
    Transit,
    /// Each stands by the other when a third country makes demands.
    Defense,
    /// Each also backs the demands that the other makes.
    Alliance,
}

impl Pact {
    pub const ALL: [Self; 4] = [Self::Trade, Self::Transit, Self::Defense, Self::Alliance];
}

/// Something that one country wants from another. Saves store the variant's position.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Demand {
    /// The node, with everyone and everything in it.
    Cession(NodeId),
    /// Trade without tariffs at a port, which also receives the fleets of the other country.
    TreatyPort(NodeId),
    /// A part of the income tax, for some years.
    Reparations,
}

impl Demand {
    pub fn node(self) -> Option<NodeId> {
        match self {
            Self::Cession(node) | Self::TreatyPort(node) => Some(node),
            Self::Reparations => None,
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
