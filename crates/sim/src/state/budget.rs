//! What states and banks owe, and what they usually earn and spend.

use std::collections::BTreeMap;

use defs::{BudgetDef, CountryDef, CountryId, WeeklyBudget};
use serde::{Deserialize, Serialize};

/// Pounds a week, averaged over the last months. Loans and what pays them back do not count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Averages {
    pub revenue: f64,
    /// Without what the state builds.
    pub regular_spending: f64,
}

impl Averages {
    /// What the scenario says, or else those of a state that has just the reserve it wants and spends
    /// what it earns.
    pub(crate) fn at_start(rules: &BudgetDef, country: &CountryDef, treasury: f64) -> Self {
        if let Some(WeeklyBudget {
            revenue,
            regular_spending,
        }) = country.weekly
        {
            return Self {
                revenue,
                regular_spending,
            };
        }
        let weekly = treasury.max(0.0) / rules.reserve.weeks.max(1.0);
        Self {
            revenue: weekly,
            regular_spending: weekly,
        }
    }
}

/// Bonds of one country in the hands of the owners of another, or of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Loan {
    /// Pounds.
    pub owed: f64,
    /// Share of them that is due each year. Loans at different rates are kept as one at their
    /// mean.
    pub interest: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PublicDebt {
    /// By the country of the lenders.
    pub loans: BTreeMap<CountryId, Loan>,
    /// Months in a row without full interest.
    pub months_missed: u32,
    pub bankruptcies: u32,
    /// `days_elapsed` from which on people lend to the state again.
    pub shut_until: u64,
}

impl PublicDebt {
    pub(crate) fn owed(&self) -> f64 {
        self.loans.values().map(|loan| loan.owed).sum()
    }
}

/// The bank of a country, and the prices that it looks at.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bank {
    /// Pounds of notes lent to owners before this month, and since.
    pub notes_before: f64,
    pub notes_issued: f64,
    /// What people pay, as a share of base prices, averaged over the last months.
    pub prices_paid: f64,
    /// What that is to be.
    pub prices_wanted: f64,
    /// Normal prices as a multiple of base prices. Wages and freight costs follow it too.
    pub level: f64,
}

impl Bank {
    pub(crate) fn new(rules: &BudgetDef) -> Self {
        Self {
            notes_before: 0.0,
            notes_issued: 0.0,
            prices_paid: rules.bank.normal_prices,
            prices_wanted: rules.bank.normal_prices,
            level: 1.0,
        }
    }

    pub(crate) fn notes(&self) -> f64 {
        self.notes_before + self.notes_issued
    }
}
