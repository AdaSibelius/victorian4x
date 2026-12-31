//! Whether anyone lends to a state, from the news of its bankruptcy and what it owes.

use defs::{CountryId, Date, Interrupt, Measure};

use super::Facts;

const DAYS_PER_YEAR: usize = 365;

/// Why nobody lends to a state today.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NoCredit {
    /// `until` is the first day on which people lend again.
    Bankrupt { since: Date, until: Date },
    /// It owes too many years of revenue.
    TooDeep,
}

impl Facts<'_> {
    pub fn no_credit(self, country: CountryId) -> Option<NoCredit> {
        let rules = &self.defs.budget.bonds;
        let today = self.snapshot.date;
        let recent = self.snapshot.log.iter().rev();
        let mut recent = recent.take_while(|entry| {
            let years = u16::try_from(rules.years_without_loans).unwrap_or(u16::MAX);
            entry.date.plus_years(years) >= today
        });
        let since = recent.find(|entry| entry.interrupt == Interrupt::Bankrupt(country));
        if let Some(since) = since.map(|entry| entry.date) {
            // Leap days do not count, so this is a day or two short of the anniversary.
            let days = rules.years_without_loans as usize * DAYS_PER_YEAR;
            let mut dates = std::iter::successors(Some(since), |date| Some(date.next_day()));
            let until = dates.nth(days).expect("dates never end");
            if today < until {
                return Some(NoCredit::Bankrupt { since, until });
            }
        }
        let owed = self.value(Measure::DebtYears(country));
        let too_deep = owed.is_some_and(|years| years >= rules.most_years);
        too_deep.then_some(NoCredit::TooDeep)
    }

    /// The same in words.
    pub fn nobody_lends(self, why: NoCredit) -> String {
        match why {
            NoCredit::Bankrupt { until, .. } => format!("Nobody lends until {until}"),
            NoCredit::TooDeep => {
                let years = self.defs.budget.bonds.most_years;
                format!("Nobody lends to a state that owes {years:.0} years of revenue")
            }
        }
    }
}
