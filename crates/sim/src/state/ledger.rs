//! The treasury, and the entries that explain it.

use defs::{Cause, CountryId};
use serde::{Deserialize, Serialize};

use super::Countries;

/// Pounds. The treasury is the sum of all fields.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ledger {
    pub opening: f64,
    /// Income is positive, spending negative; one amount per [`Posting`], in their order.
    pub posted: [f64; Posting::ALL.len()],
}

/// Why a treasury changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Posting {
    IncomeTax,
    PublicWages,
    PublicPurchases,
    ConstructionMaterials,
    StartupCapital,
    Tariffs,
}

impl Posting {
    /// Saves store ledger amounts in this order.
    pub const ALL: [Self; 6] = [
        Self::IncomeTax,
        Self::PublicWages,
        Self::PublicPurchases,
        Self::ConstructionMaterials,
        Self::StartupCapital,
        Self::Tariffs,
    ];

    pub(crate) fn cause(self) -> Cause {
        match self {
            Self::IncomeTax => Cause::IncomeTax,
            Self::PublicWages => Cause::PublicWages,
            Self::PublicPurchases => Cause::PublicPurchases,
            Self::ConstructionMaterials => Cause::ConstructionMaterials,
            Self::StartupCapital => Cause::StartupCapital,
            Self::Tariffs => Cause::Tariffs,
        }
    }
}

impl Countries {
    pub(crate) fn post(&mut self, country: CountryId, posting: Posting, pounds: f64) {
        self.treasury[country] += pounds;
        self.ledger[country].posted[posting as usize] += pounds;
    }

    pub(crate) fn open_ledgers(&mut self) {
        for (ledger, treasury) in self.ledger.iter_mut().zip(self.treasury.iter()) {
            *ledger = Ledger::opening(*treasury);
        }
    }
}

impl Ledger {
    pub(crate) fn opening(treasury: f64) -> Self {
        Self {
            opening: treasury,
            ..Self::default()
        }
    }
}
