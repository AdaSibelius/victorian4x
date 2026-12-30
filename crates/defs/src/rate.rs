//! What a government sets a number for, besides its tariffs.

use std::ops::{Index, IndexMut};

use serde::{Deserialize, Serialize};

/// Saves and command logs store the variant's position: add new variants at the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Rate {
    /// Share of all wages, dividends, and other income.
    IncomeTax,
    /// Share of what plots yield. Landlords pay it for their part, the rent.
    LandTax,
    /// Share of the price of whatever people buy beyond their basic needs.
    Comforts,
    /// Share of the price of basic needs.
    Necessities,
    /// Pounds for each ton that a ship loads or lands.
    PortDues,
    /// Share of the basic needs of people without a living that the state pays for.
    PoorRelief,
    /// Teachers for every 1,000 people.
    Schools,
    /// How much prices are to rise in a year, as a share. The bank follows it.
    PriceGoal,
    /// Share of what private businesses pass on to those they belong to.
    ProfitTax,
    /// Share of the cost of what companies build that the state pays.
    Subsidy,
}

impl Rate {
    pub const ALL: [Self; 10] = [
        Self::IncomeTax,
        Self::LandTax,
        Self::Comforts,
        Self::Necessities,
        Self::PortDues,
        Self::PoorRelief,
        Self::Schools,
        Self::PriceGoal,
        Self::ProfitTax,
        Self::Subsidy,
    ];
}

/// One value for every [`Rate`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rates<T = f64> {
    pub income_tax: T,
    pub land_tax: T,
    pub comforts: T,
    pub necessities: T,
    pub port_dues: T,
    pub poor_relief: T,
    pub schools: T,
    pub price_goal: T,
    pub profit_tax: T,
    pub subsidy: T,
}

impl<T> Index<Rate> for Rates<T> {
    type Output = T;

    fn index(&self, rate: Rate) -> &T {
        match rate {
            Rate::IncomeTax => &self.income_tax,
            Rate::LandTax => &self.land_tax,
            Rate::Comforts => &self.comforts,
            Rate::Necessities => &self.necessities,
            Rate::PortDues => &self.port_dues,
            Rate::PoorRelief => &self.poor_relief,
            Rate::Schools => &self.schools,
            Rate::PriceGoal => &self.price_goal,
            Rate::ProfitTax => &self.profit_tax,
            Rate::Subsidy => &self.subsidy,
        }
    }
}

impl<T> IndexMut<Rate> for Rates<T> {
    fn index_mut(&mut self, rate: Rate) -> &mut T {
        match rate {
            Rate::IncomeTax => &mut self.income_tax,
            Rate::LandTax => &mut self.land_tax,
            Rate::Comforts => &mut self.comforts,
            Rate::Necessities => &mut self.necessities,
            Rate::PortDues => &mut self.port_dues,
            Rate::PoorRelief => &mut self.poor_relief,
            Rate::Schools => &mut self.schools,
            Rate::PriceGoal => &mut self.price_goal,
            Rate::ProfitTax => &mut self.profit_tax,
            Rate::Subsidy => &mut self.subsidy,
        }
    }
}
