//! Why a treasury changed.

use serde::{Deserialize, Serialize};

use crate::{Cause, Corporate};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Posting {
    IncomeTax,
    PublicWages,
    PublicPurchases,
    ConstructionMaterials,
    StartupCapital,
    Tariffs,
    OfficialPay,
    SoldierPay,
    BuilderPay,
    LandTax,
    ComfortExcise,
    NecessityExcise,
    PortDues,
    BankProfit,
    PoorRelief,
    Schools,
    /// On bonds.
    Interest,
    /// Bonds sold.
    Borrowing,
    /// Bonds bought back.
    Repayment,
    Reparations,
    ProfitTax,
    /// On the part of companies that belongs to the state.
    StateDividends,
    /// For what companies build.
    Subsidies,
    CharterFees,
}

impl Posting {
    /// Saves store ledger amounts in this order.
    pub const ALL: [Self; 24] = [
        Self::IncomeTax,
        Self::PublicWages,
        Self::PublicPurchases,
        Self::ConstructionMaterials,
        Self::StartupCapital,
        Self::Tariffs,
        Self::OfficialPay,
        Self::SoldierPay,
        Self::BuilderPay,
        Self::LandTax,
        Self::ComfortExcise,
        Self::NecessityExcise,
        Self::PortDues,
        Self::BankProfit,
        Self::PoorRelief,
        Self::Schools,
        Self::Interest,
        Self::Borrowing,
        Self::Repayment,
        Self::Reparations,
        Self::ProfitTax,
        Self::StateDividends,
        Self::Subsidies,
        Self::CharterFees,
    ];

    pub fn cause(self) -> Cause {
        match self {
            Self::IncomeTax => Cause::IncomeTax,
            Self::PublicWages => Cause::PublicWages,
            Self::PublicPurchases => Cause::PublicPurchases,
            Self::ConstructionMaterials => Cause::ConstructionMaterials,
            Self::StartupCapital => Cause::StartupCapital,
            Self::Tariffs => Cause::Tariffs,
            Self::OfficialPay => Cause::OfficialPay,
            Self::SoldierPay => Cause::SoldierPay,
            Self::BuilderPay => Cause::BuilderPay,
            Self::LandTax => Cause::LandTax,
            Self::ComfortExcise => Cause::ComfortExcise,
            Self::NecessityExcise => Cause::NecessityExcise,
            Self::PortDues => Cause::PortDues,
            Self::BankProfit => Cause::BankProfit,
            Self::PoorRelief => Cause::PoorRelief,
            Self::Schools => Cause::Schools,
            Self::Interest => Cause::Interest,
            Self::Borrowing => Cause::Borrowing,
            Self::Repayment => Cause::Repayment,
            Self::Reparations => Cause::ReparationsPaid,
            Self::ProfitTax => Cause::Corporate(Corporate::ProfitTax),
            Self::StateDividends => Cause::Corporate(Corporate::StateDividends),
            Self::Subsidies => Cause::Corporate(Corporate::Subsidies),
            Self::CharterFees => Cause::Corporate(Corporate::CharterFees),
        }
    }

    /// Money that comes or goes for good and may do so again: neither a debt made or paid off, nor a
    /// fee paid once.
    pub fn is_lasting(self) -> bool {
        !matches!(self, Self::Borrowing | Self::Repayment | Self::CharterFees)
    }

    /// Spending that comes back week after week, unlike what a country builds.
    pub fn is_regular(self) -> bool {
        self.is_lasting()
            && !matches!(
                self,
                Self::ConstructionMaterials
                    | Self::StartupCapital
                    | Self::BuilderPay
                    | Self::Subsidies
            )
    }
}
