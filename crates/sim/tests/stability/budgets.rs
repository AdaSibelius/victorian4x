//! The operator's targets for treasuries, debts, and prices from 1836 to 1914 (issue #46, ADR-064):
//! each country has to meet its own, whoever is played, while its treasury sets the rates.

use std::ops::RangeInclusive;
use std::sync::Arc;

use defs::{CountryId, Date, Posting};
use sim::{State, World};

use crate::CHANNEL_1836;

/// The bounds for one country in every period of [`PERIODS`] and for every seed.
struct Targets {
    country: &'static str,
    /// The treasury in weeks of regular spending.
    treasury: RangeInclusive<f64>,
    /// Years of revenue.
    debt: RangeInclusive<f64>,
    /// The most of its revenue that interest takes.
    interest: f64,
    /// What people pay, as a share of what the same goods cost at base prices.
    prices: RangeInclusive<f64>,
}

const TARGETS: [Targets; 3] = [
    Targets {
        country: "britain",
        treasury: 6.0..=20.0,
        debt: 0.3..=1.5,
        interest: 0.06,
        prices: 0.6..=1.0,
    },
    Targets {
        country: "france",
        treasury: 6.0..=20.0,
        debt: 0.3..=3.5,
        interest: 0.12,
        prices: 0.6..=1.35,
    },
    Targets {
        country: "prussia",
        treasury: 6.0..=20.0,
        debt: 0.3..=1.5,
        interest: 0.06,
        prices: 0.6..=1.0,
    },
];

/// New Year's Days between which everything is averaged.
const PERIODS: [i32; 4] = [1836, 1866, 1906, 1914];
/// The most of all money that a treasury may hold on average.
const MOST_IN_A_TREASURY: f64 = 0.10;

/// Sums over the weeks of a period.
#[derive(Clone, Copy, Default)]
struct Sums {
    weeks: f64,
    treasury: f64,
    treasury_of_all: f64,
    debt: f64,
    interest: f64,
    revenue: f64,
    prices: f64,
}

impl Sums {
    fn add_week(&mut self, world: &World, country: CountryId) {
        let state = world.state();
        let countries = &state.countries;
        let (treasury, averages) = (countries.treasury[country], countries.averages[country]);
        self.weeks += 1.0;
        self.treasury += treasury / averages.regular_spending;
        self.treasury_of_all += treasury / money(state);
        self.debt += world.explain_debt_years(country, None);
        self.interest -= countries.ledger[country].posted[Posting::Interest as usize];
        self.revenue += averages.revenue;
        self.prices += world.explain_prices_paid(country, None);
    }

    /// Everything that is not within its bounds.
    fn missed(&self, targets: &Targets) -> Vec<String> {
        let average = |sum: f64| sum / self.weeks;
        let results = [
            (
                "weeks of spending in the treasury",
                average(self.treasury),
                &targets.treasury,
            ),
            (
                "of all money in the treasury",
                average(self.treasury_of_all),
                &(0.0..=MOST_IN_A_TREASURY),
            ),
            ("years of revenue owed", average(self.debt), &targets.debt),
            (
                "of its revenue spent on interest",
                self.interest / self.revenue,
                &(0.0..=targets.interest),
            ),
            ("of base prices paid", average(self.prices), &targets.prices),
        ];
        let failed = results
            .iter()
            .filter(|(_, value, bounds)| !bounds.contains(value));
        failed
            .map(|(what, value, _)| format!("{}: {value:.3} {what}", targets.country))
            .collect()
    }
}

/// In all treasuries and purses, notes included.
fn money(state: &State) -> f64 {
    let treasuries: f64 = state.countries.treasury.iter().sum();
    let firms: f64 = state.buildings.cash.iter().sum();
    let pops: f64 = state.pops.wealth.iter().sum();
    let projects = state.nodes.projects.iter().flatten();
    let owners: f64 = projects.filter_map(|project| project.purse).sum();
    let companies: f64 = state.companies.cash.iter().sum();
    treasuries + firms + companies + pops + owners
}

/// `played` is a country whose player does nothing, or nobody.
pub fn check(played: &str, seed: u64) {
    let mut defs = (**CHANNEL_1836).clone();
    let chosen = defs.scenario.choose_player(played);
    chosen.expect("it is a country, or nobody");
    let countries = TARGETS.map(|targets| {
        let mut countries = defs.scenario.countries.ids();
        let found = countries.find(|id| defs.scenario.countries[*id].key == targets.country);
        found.expect("the scenario has it")
    });
    let mut world = World::new(Arc::new(defs), seed);
    let mut missed = Vec::new();
    for (from, until) in PERIODS.iter().zip(&PERIODS[1..]) {
        let end = Date::new(*until, 1, 1).expect("New Year's Day");
        let mut sums = [Sums::default(); 3];
        while world.state().date < end {
            world.tick_day();
            let state = world.state();
            // The day before the next week begins, when everything of this one is posted.
            if state.days_elapsed % 7 != 6 {
                continue;
            }
            for (sums, country) in sums.iter_mut().zip(countries) {
                sums.add_week(&world, country);
                // No credit, but for a rounding trace.
                let treasury = state.countries.treasury[country];
                assert!(treasury > -1e-3, "seed {seed}, {}: {treasury}", state.date);
            }
        }
        for (sums, targets) in sums.iter().zip(&TARGETS) {
            let failed = sums.missed(targets).into_iter();
            missed.extend(failed.map(|what| format!("{from}-{until} {what}")));
        }
    }
    for (country, targets) in countries.into_iter().zip(&TARGETS) {
        let bankruptcies = world.state().countries.debt[country].bankruptcies;
        if bankruptcies > 0 {
            missed.push(format!("{}: {bankruptcies} bankruptcies", targets.country));
        }
    }
    assert!(missed.is_empty(), "seed {seed}: {}", missed.join("; "));
}
