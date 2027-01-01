//! What treasuries, debts, and prices were like in each period of a campaign.

use std::collections::BTreeMap;

use defs::{CountryId, Date, Scenario};
use serde::Serialize;
use sim::World;

use super::budget_targets::{money, Results, Sums, PERIODS, TARGETS};
use super::iso;

/// Averages over the weeks of one period.
#[derive(Serialize)]
pub struct Budget {
    country: String,
    from: String,
    until: String,
    treasury_weeks: f64,
    debt_years: f64,
    interest_share: f64,
    prices_paid: f64,
    treasury_share_of_all_money: f64,
}

#[derive(Default)]
pub struct Budgets {
    /// By position in [`PERIODS`].
    sums: BTreeMap<(usize, CountryId), Sums>,
}

impl Budgets {
    /// After a tick that began on `yesterday`.
    pub fn day_passed(&mut self, world: &World, yesterday: Date) {
        let state = world.state();
        if state.days_elapsed % 7 != 6 {
            return;
        }
        let Some(period) = period_of(yesterday) else {
            return;
        };
        let money = money(state);
        for country in world.defs().scenario.countries.ids() {
            let sums = self.sums.entry((period, country)).or_default();
            sums.add_week(world, country, money);
        }
    }

    /// The figures of every country.
    pub fn rows(&self, scenario: &Scenario, end: Date) -> Vec<Budget> {
        let rows = self.sums.iter().map(|((period, country), sums)| {
            let [from, until] = [*period, period + 1].map(|at| new_year(PERIODS[at]));
            let [treasury_weeks, debt_years, interest_share, prices_paid] = sums.figures();
            Budget {
                country: scenario.countries[*country].key.clone(),
                from: iso(from.max(scenario.start)),
                until: iso(until.min(end)),
                treasury_weeks,
                debt_years,
                interest_share,
                prices_paid,
                treasury_share_of_all_money: sums.share_of_all_money(),
            }
        });
        rows.collect()
    }

    /// What the targets are about, in each period that the campaign covers. Nothing where not every
    /// country has its own.
    pub fn results(&self, scenario: &Scenario, end: Date) -> Results {
        let of = |key: &str| {
            let mut countries = scenario.countries.ids();
            countries.find(|id| scenario.countries[*id].key == key)
        };
        let found = TARGETS.map(|targets| of(targets.country));
        let [Some(a), Some(b), Some(c)] = found else {
            return Results::new();
        };
        if scenario.countries.len() != found.len() {
            return Results::new();
        }
        let periods = PERIODS.windows(2).enumerate().filter(|(_, period)| {
            scenario.start <= new_year(period[0]) && new_year(period[1]) <= end
        });
        let figures = |period, country| self.sums[&(period, country)].figures();
        let results = periods.map(|(period, _)| [a, b, c].map(|id| figures(period, id)));
        results.collect()
    }
}

pub fn new_year(year: i32) -> Date {
    Date::new(year, 1, 1).expect("every year has a first day")
}

fn period_of(date: Date) -> Option<usize> {
    let mut periods = PERIODS.windows(2);
    periods.position(|period| (new_year(period[0])..new_year(period[1])).contains(&date))
}
