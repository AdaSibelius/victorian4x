//! What treasuries, debts, and prices were like in each period of a campaign.

use std::collections::BTreeMap;

use defs::{CountryId, Date, Scenario};
use serde::Serialize;
use sim::World;

use super::budget_targets::{money, Sums, PERIODS, TARGETS};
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

    /// The figures, and every target that was missed. There are none to miss where not each country
    /// has its own, nor in a period that the campaign does not cover.
    pub fn finish(&self, scenario: &Scenario, end: Date) -> (Vec<Budget>, Vec<String>) {
        let targets_of = |key: &str| TARGETS.iter().find(|targets| targets.country == key);
        let mut countries = scenario.countries.iter();
        let has_targets = countries.all(|country| targets_of(&country.key).is_some());
        let (mut budgets, mut missed) = (Vec::new(), Vec::new());
        for ((period, country), sums) in &self.sums {
            let period = &PERIODS[*period..=period + 1];
            let [from, until] = [period[0], period[1]].map(new_year);
            let key = &scenario.countries[*country].key;
            let figures = sums.figures();
            if has_targets && scenario.start <= from && until <= end {
                missed.extend(targets_of(key).map(|t| t.missed(period, &figures, 0.0)));
            }
            let [treasury_weeks, debt_years, interest_share, prices_paid] = figures;
            budgets.push(Budget {
                country: key.clone(),
                from: iso(from.max(scenario.start)),
                until: iso(until.min(end)),
                treasury_weeks,
                debt_years,
                interest_share,
                prices_paid,
                treasury_share_of_all_money: sums.share_of_all_money(),
            });
        }
        (budgets, missed.concat())
    }
}

pub fn new_year(year: i32) -> Date {
    Date::new(year, 1, 1).expect("every year has a first day")
}

fn period_of(date: Date) -> Option<usize> {
    let mut periods = PERIODS.windows(2);
    periods.position(|period| (new_year(period[0])..new_year(period[1])).contains(&date))
}
