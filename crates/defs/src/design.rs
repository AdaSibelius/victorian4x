//! Designs: ship classes and army patterns, put together from components.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::{ComponentDef, ComponentId, ComponentKind, GoodId, IdVec};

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
    /// [`Parts::check`] to say.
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

    /// What these would be a design of. Whether their techs are known is another question.
    pub fn check(&self, components: &IdVec<ComponentId, ComponentDef>) -> Result<Arm, DesignFlaw> {
        let mut arms = None;
        let (mut seen, mut hulls, mut capacity, mut load) = (BTreeSet::new(), 0_u32, 0.0, 0.0);
        let (mut engine, mut burns, mut bunker) = (false, false, false);
        for part in self.iter() {
            let def = components.get(part.component);
            let kind = def.ok_or(DesignFlaw::UnknownComponent)?.kind;
            if part.count == 0 {
                return Err(DesignFlaw::ZeroCount);
            }
            if !seen.insert(part.component) {
                return Err(DesignFlaw::ListedTwice);
            }
            if *arms.get_or_insert(kind.arm()) != kind.arm() {
                return Err(DesignFlaw::MixedArms);
            }
            load += kind.load() * f64::from(part.count);
            match kind {
                ComponentKind::Hull { capacity: tons } => {
                    hulls += u32::from(part.count);
                    capacity = tons;
                }
                ComponentKind::Engine {
                    coal_tons_per_day, ..
                } => {
                    engine = true;
                    burns |= coal_tons_per_day > 0.0;
                }
                ComponentKind::Bunker { .. } => bunker = true,
                _ => {}
            }
        }
        let arm = arms.ok_or(DesignFlaw::NoParts)?;
        if arm == Arm::Armies {
            return Ok(arm);
        }
        if hulls != 1 {
            return Err(DesignFlaw::NotOneHull);
        }
        if !engine {
            return Err(DesignFlaw::NoEngine);
        }
        if burns && !bunker {
            return Err(DesignFlaw::NoBunker);
        }
        if load > capacity {
            return Err(DesignFlaw::Overloaded);
        }
        Ok(arm)
    }
}

/// Why parts make no ship or army.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DesignFlaw {
    #[error("there is no such component")]
    UnknownComponent,
    #[error("a design needs at least one component")]
    NoParts,
    #[error("a component is listed with a count of zero")]
    ZeroCount,
    #[error("a component is listed twice")]
    ListedTwice,
    #[error("ships and armies cannot share a design")]
    MixedArms,
    #[error("a ship needs exactly one hull")]
    NotOneHull,
    #[error("a ship needs an engine or sails")]
    NoEngine,
    #[error("an engine that burns coal needs a bunker")]
    NoBunker,
    #[error("the parts weigh more than the hull can carry")]
    Overloaded,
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
