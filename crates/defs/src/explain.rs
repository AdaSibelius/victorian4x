//! Derivations: how a displayed number came about, as terms that add up to it.

use serde::{Deserialize, Serialize};

use crate::{CountryId, GoodId, NodeId};

/// One line of a derivation. The amounts of all lines sum to the explained value.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Term {
    pub cause: Cause,
    /// Set when the cause multiplies everything above it; `amount` is what that changed.
    pub factor: Option<f64>,
    pub amount: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cause {
    // Production
    BaseOutput,
    Harvest,
    Throughput,
    Staffing,
    InputFill,
    EquipmentCondition,

    // Prices and wages
    BasePrice,
    ReferenceWage,
    /// What is left of last period's distance from the base price or reference wage.
    CarriedOver,
    /// Demand above supply raises a price or wage, supply above demand lowers it.
    Scarcity,

    // Standard of living
    BasicNeed(GoodId),
    LuxuryNeed(GoodId),

    // Treasury
    OpeningBalance,
    IncomeTax,
    PublicWages,
    /// Inputs and equipment of buildings that sell nothing.
    PublicPurchases,
    ConstructionMaterials,
    /// Working capital granted to newly built levels.
    StartupCapital,
    Tariffs,
    /// The part of the tariffs charged on one good from one country.
    TariffOn {
        partner: CountryId,
        good: GoodId,
    },

    // Freight
    /// Moving one ton the length of a link.
    Distance,
    /// The surcharge on a link that is nearly full.
    Congestion,
    LinkLevels,
    Blockade,
    /// A good's part in the load of a link.
    Cargo(GoodId),
    ArrivedFrom(NodeId),
    SentTo(NodeId),
}
