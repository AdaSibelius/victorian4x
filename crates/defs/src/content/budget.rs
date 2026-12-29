//! Shape of `budget.ron`: the tunable numbers behind taxes, public spending, bonds, and banks.

use serde::{Deserialize, Serialize};

use super::check::Entry;
use super::error::DefsError;
use crate::{Rate, Rates};

pub(super) const FILE: &str = "budget.ron";
/// Used by every data directory without its own file.
pub(super) const STANDARD: &str = include_str!("budget.ron");

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BudgetDef {
    pub rates: Rates<RateRules>,
    pub automation: AutomationRules,
    pub reserve: ReserveRules,
    pub bonds: BondRules,
    pub schools: SchoolRules,
    pub bank: BankRules,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RateRules {
    /// In every country that the scenario gives no other.
    pub start: f64,
    pub least: f64,
    pub most: f64,
}

/// How a treasury sets its own rates.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AutomationRules {
    /// Whether every country starts with it.
    pub at_start: bool,
    /// Years of revenue that the state wants to owe.
    pub debt_years: f64,
    /// Share of the way there that it wants to cover in a year.
    pub speed: f64,
    /// The largest surplus or deficit it wants, as a share of revenue.
    pub most_surplus: f64,
    /// How far, as a share of revenue, the surplus may be from the wanted one.
    pub tolerance: f64,
    pub taxes: Vec<RateSteps>,
    /// Moved once every tax is at its end.
    pub relief: RateSteps,
    /// Relief below this comes back before any tax falls.
    pub usual_relief: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RateSteps {
    pub rate: Rate,
    pub least: f64,
    pub most: f64,
    /// Change in a month.
    pub step: f64,
}

/// The money that a state keeps at hand.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReserveRules {
    /// Weeks of regular spending.
    pub weeks: f64,
    /// Weeks over which revenue and spending are averaged.
    pub average_weeks: f64,
    /// Share of the reserve below which the state sells bonds to fill it up.
    pub borrow_below: f64,
    /// Share of it above which the state buys bonds back.
    pub repay_above: f64,
    /// Share of what is above the reserve that goes into that each week.
    pub repay_share: f64,
}

/// Interest is a share of the debt and is due every year.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BondRules {
    pub interest: f64,
    /// Added for each year of revenue that the state owes.
    pub interest_per_year_owed: f64,
    pub interest_per_bankruptcy: f64,
    pub bankruptcies_that_count: u32,
    pub most_interest: f64,
    /// Years of revenue owed at which nobody lends any more.
    pub most_years: f64,
    /// Share of their savings that owners lend in a week.
    pub lending_share: f64,
    /// Months in a row without full interest that make a state bankrupt.
    pub patience_months: u32,
    /// Share of the debt that a bankrupt state still owes.
    pub kept_after_bankruptcy: f64,
    pub years_without_loans: u32,
    /// Points of relations that a bankruptcy costs with every country of the lenders.
    pub relations: f64,
    /// Pounds below which a debt is paid off at once.
    pub smallest: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SchoolRules {
    /// Added speed of learning a trade for each teacher among 1,000 people, as a share.
    pub learning: f64,
}

/// What moves the price level of a country, and how its bank creates money.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BankRules {
    /// What people pay when prices are normal, as a share of base prices.
    pub normal_prices: f64,
    /// Share of the gap between prices paid and normal ones that normal prices follow each month.
    pub price_level_speed: f64,
    /// Months over which the prices paid are averaged.
    pub average_months: f64,
    /// Months from the start of the campaign before banks issue notes.
    pub opens_after_months: u32,
    /// Share of the gap between wanted and actual prices, times all money in the country, that the
    /// bank lends or calls in each month.
    pub speed: f64,
    /// The most of that in a month, as a share of all money in the country.
    pub most_change: f64,
    /// The most notes, as a share of all money in the country.
    pub most_notes: f64,
    /// Share of their savings that owners can pay back in a month.
    pub repay_share: f64,
    /// Share of a loan that owners pay each year.
    pub interest: f64,
}

impl BudgetDef {
    /// The built-in numbers, for definitions that came without any.
    pub fn standard() -> Self {
        ron::from_str(STANDARD).expect("the built-in budget is valid")
    }

    pub(super) fn check(&self) -> Result<(), DefsError> {
        let at = |entry| Entry { file: FILE, entry };

        let rates = at("rates");
        for rate in Rate::ALL {
            let rules = self.rates[rate];
            rates.finite("least", rules.least)?;
            rates.not_below("start", rules.start, rules.least)?;
            rates.not_below("most", rules.most, rules.start)?;
        }

        let (automation, rules) = (at("automation"), &self.automation);
        automation.not_negative("debt_years", rules.debt_years)?;
        automation.below_one("speed", rules.speed)?;
        automation.below_one("most_surplus", rules.most_surplus)?;
        automation.below_one("tolerance", rules.tolerance)?;
        let steps = || rules.taxes.iter().chain([&rules.relief]);
        automation.distinct("taxes", steps().map(|steps| steps.rate))?;
        for steps in steps() {
            let bounds = self.rates[steps.rate];
            automation.positive("step", steps.step)?;
            automation.not_below("least", steps.least, bounds.least)?;
            automation.positive("most", steps.most)?;
            automation.not_below("most", steps.most, steps.least)?;
            automation.not_below("most", bounds.most, steps.most)?;
        }
        automation.not_below("usual_relief", rules.usual_relief, rules.relief.least)?;
        automation.not_below("most", rules.relief.most, rules.usual_relief)?;

        let (reserve, rules) = (at("reserve"), &self.reserve);
        reserve.not_negative("weeks", rules.weeks)?;
        reserve.not_below("average_weeks", rules.average_weeks, 1.0)?;
        reserve.share("borrow_below", rules.borrow_below)?;
        reserve.not_below("repay_above", rules.repay_above, 1.0)?;
        reserve.below_one("repay_share", rules.repay_share)?;

        let (bonds, rules) = (at("bonds"), &self.bonds);
        bonds.not_negative("interest", rules.interest)?;
        bonds.not_negative("interest_per_year_owed", rules.interest_per_year_owed)?;
        bonds.not_negative("interest_per_bankruptcy", rules.interest_per_bankruptcy)?;
        bonds.not_below("most_interest", rules.most_interest, rules.interest)?;
        bonds.not_negative("most_years", rules.most_years)?;
        bonds.below_one("lending_share", rules.lending_share)?;
        bonds.positive("patience_months", rules.patience_months.into())?;
        bonds.below_one("kept_after_bankruptcy", rules.kept_after_bankruptcy)?;
        bonds.not_negative("relations", rules.relations)?;
        bonds.not_negative("smallest", rules.smallest)?;

        at("schools").not_negative("learning", self.schools.learning)?;

        let (bank, rules) = (at("bank"), &self.bank);
        bank.positive("normal_prices", rules.normal_prices)?;
        bank.below_one("price_level_speed", rules.price_level_speed)?;
        bank.not_below("average_months", rules.average_months, 1.0)?;
        bank.not_negative("speed", rules.speed)?;
        bank.below_one("most_change", rules.most_change)?;
        bank.below_one("most_notes", rules.most_notes)?;
        bank.below_one("repay_share", rules.repay_share)?;
        bank.not_negative("interest", rules.interest)
    }
}
