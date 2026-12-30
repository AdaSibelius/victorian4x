//! Shapes of the definition files in `data/`.
//!
//! Each type parameter is a reference to another definition. In a file it is that definition's
//! string `key`; after `load_defs` it is a typed ID. One declaration serves both, so the file
//! format and the loaded form cannot drift apart. The defaults are the loaded form.

use serde::{Deserialize, Serialize};

use crate::{Arm, GoodId, MethodId, ProfessionId, TechId};

/// A quantity of one good, in the unit its base price refers to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Amount<G = GoodId> {
    pub good: G,
    pub amount: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoodDef {
    pub key: String,
    pub name: String,
    /// Pounds per unit. Market prices move around this.
    pub base_price: f64,
    /// Freight weight of one unit.
    pub tons_per_unit: f64,
}

/// A building type. Buildings at nodes refer to it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildingDef<G = GoodId, M = MethodId> {
    pub key: String,
    pub name: String,
    /// Goods consumed to build one level.
    pub construction_cost: Vec<Amount<G>>,
    /// Days to build one level when every good is delivered.
    pub construction_days: u32,
    /// Production methods it can run; at least one.
    pub methods: Vec<M>,
}

/// How a building turns inputs into outputs. Quantities are per level and week.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MethodDef<G = GoodId, P = ProfessionId, T = TechId> {
    pub key: String,
    pub name: String,
    pub inputs: Vec<Amount<G>>,
    pub outputs: Vec<Amount<G>>,
    pub workforce: Vec<Staff<P>>,
    /// Capital goods installed per level: bought to switch to this method, then worn down.
    pub equipment: Vec<Amount<G>>,
    /// Omit when available from the start.
    pub unlocked_by: Option<T>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Staff<P = ProfessionId> {
    pub profession: P,
    pub workers: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TechBranch {
    Industry,
    Society,
    /// Military and naval.
    Military,
}

impl TechBranch {
    /// Saves store the state of each branch in this order.
    pub const ALL: [Self; 3] = [Self::Industry, Self::Society, Self::Military];
}

/// Number of historical industrial eras (1836–1914).
pub const MAX_ERA: u8 = 4;

fn default_era() -> u8 {
    1
}

/// What a tech unlocks is stated by the unlocked definition, in its `unlocked_by`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TechDef<T = TechId> {
    pub key: String,
    pub name: String,
    pub branch: TechBranch,
    /// Historical industrial era (1–4). Defaults to 1 when omitted in legacy files.
    #[serde(default = "default_era")]
    pub era: u8,
    /// Research points.
    pub cost: f64,
    /// Techs that must be known first.
    pub requires: Vec<T>,
}

/// A part used by the ship and army equipment designer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComponentDef<G = GoodId, T = TechId> {
    pub key: String,
    pub name: String,
    pub kind: ComponentKind,
    pub cost: Vec<Amount<G>>,
    /// Omit when available from the start.
    pub unlocked_by: Option<T>,
}

/// Ship parts state the tonnage they take up inside a hull.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ComponentKind {
    /// `capacity` is the tonnage available to the other parts.
    Hull {
        capacity: f64,
    },
    /// Engine with its boilers.
    Engine {
        tons: f64,
        horsepower: f64,
        coal_tons_per_day: f64,
    },
    Armor {
        tons: f64,
        rating: f64,
    },
    Gun {
        tons: f64,
        firepower: f64,
    },
    Bunker {
        tons: f64,
        coal_tons: f64,
    },
    Infantry {
        soldiers: u32,
        firepower: f64,
    },
    Artillery {
        soldiers: u32,
        firepower: f64,
    },
}

impl ComponentKind {
    pub fn arm(self) -> Arm {
        match self {
            Self::Hull { .. }
            | Self::Engine { .. }
            | Self::Armor { .. }
            | Self::Gun { .. }
            | Self::Bunker { .. } => Arm::Ships,
            Self::Infantry { .. } | Self::Artillery { .. } => Arm::Armies,
        }
    }

    /// Tons taken up in a hull.
    pub fn load(self) -> f64 {
        match self {
            Self::Engine { tons, .. }
            | Self::Armor { tons, .. }
            | Self::Gun { tons, .. }
            | Self::Bunker { tons, .. } => tons,
            Self::Hull { .. } | Self::Infantry { .. } | Self::Artillery { .. } => 0.0,
        }
    }
}

/// A kind of transport link. Capacity and cost scale with the link's level and distance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkModeDef<G = GoodId, T = TechId> {
    pub key: String,
    pub name: String,
    /// Sea lanes connect ports and can be blockaded.
    pub sea: bool,
    /// Tons per week for each level.
    pub capacity_per_level: f64,
    /// Pounds to move one ton one kilometer.
    pub cost_per_ton_km: f64,
    pub km_per_day: f64,
    /// Goods consumed to add one level.
    pub upgrade_cost: Vec<Amount<G>>,
    /// Omit when available from the start.
    pub unlocked_by: Option<T>,
}

/// Needs are per 1,000 people and week.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfessionDef<G = GoodId> {
    pub key: String,
    pub name: String,
    /// Filled first when a market runs short.
    pub basic_needs: Vec<Amount<G>>,
    /// Filled last.
    pub luxury_needs: Vec<Amount<G>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InterestGroupDef<P = ProfessionId> {
    pub key: String,
    pub name: String,
    pub support: Vec<Support<P>>,
}

/// How strongly a profession leans to an interest group, relative to its other groups.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Support<P = ProfessionId> {
    pub profession: P,
    pub weight: f64,
}
