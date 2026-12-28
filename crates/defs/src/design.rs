//! Designs: ship classes and army patterns, put together from components.

use serde::{Deserialize, Serialize};

use crate::{ComponentId, GoodId};

/// Ships and armies share no components, builders, or ways to move.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Arm {
    Ships,
    Armies,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    pub component: ComponentId,
    /// In each ship or army.
    pub count: u16,
}

/// The components of a design. Of a fixed size, so that a command which carries it is as easy to
/// pass around and log as any other. Saves store every slot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parts {
    slots: [Option<Part>; Self::MOST],
}

impl Parts {
    /// Different components in one design.
    pub const MOST: usize = 8;

    /// `None` when there are more than [`Parts::MOST`]. Whether they make a sound design is for
    /// the simulation to say.
    pub fn new(parts: &[Part]) -> Option<Self> {
        let mut slots = [None; Self::MOST];
        for (at, part) in parts.iter().enumerate() {
            *slots.get_mut(at)? = Some(*part);
        }
        Some(Self { slots })
    }

    pub fn iter(&self) -> impl Iterator<Item = Part> + '_ {
        self.slots.iter().flatten().copied()
    }
}

/// A number that follows from the parts of a design alone, for one ship or army.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DesignStat {
    /// Tons that the parts take up in the hull.
    Load,
    /// Tons of hull and parts.
    Displacement,
    /// Knots at full steam or sail.
    Speed,
    /// Tons of coal a day at full steam.
    CoalBurn,
    /// Tons of coal on board when the bunkers are full.
    Bunkers,
    /// Kilometers at full speed, starting with full bunkers.
    Range,
    Armor,
    Firepower,
    Soldiers,
    /// Units of a good that go into it.
    Cost(GoodId),
}
