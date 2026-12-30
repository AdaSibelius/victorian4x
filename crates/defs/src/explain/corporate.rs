//! Why numbers of companies and of the links they run change.

use serde::{Deserialize, Serialize};

use crate::GoodId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Corporate {
    /// What a company learned from having several places of business.
    Specialization,
    ProfitTax,
    /// Paid to the state for the part of companies that belongs to it.
    StateDividends,
    /// Paid by the state for what companies build.
    Subsidies,
    CharterFees,
    /// What businesses passed on, less the tax on it.
    PassedOn,
    /// Given to businesses that ran out of money.
    Rescues,
    SharesSold,
    /// Paid to those who own shares.
    DividendsPaid,
    /// Set aside for what is being built, less what came back.
    Expansion,
    /// Paid for businesses that belonged to others.
    Takeovers,
    /// What carriers get of the normal fares.
    Fares,
    /// What a full link charges on top of them.
    Surcharges,
    /// Bought to keep links in repair.
    UpkeepGoods,
    /// The cash of all companies.
    Companies,
    /// What a company has itself, besides its businesses.
    CashAtHand,
    /// Everything that a company has.
    Worth,
    /// What the equipment of a business costs today.
    EquipmentValue,
    /// Share of a good offered by one company.
    MarketShare,
    /// The share that a company may have without holding anything back.
    FreeShare,
    /// How much a link can carry in its state of repair.
    Repair,
    /// Supplies of a good that a link lacked over the last weeks.
    LackOf(GoodId),
}
