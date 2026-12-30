//! The operator's targets for treasuries, debts, and prices from 1836 to 1914 (issue #46, ADR-064):
//! each country has to meet its own on average over all seeds, whoever is played, while its treasury
//! sets the rates. A few campaigns may miss one, by a little.

use std::ops::RangeInclusive;
use std::sync::{Arc, OnceLock};

use defs::{CountryId, Date, Posting};
use sim::{State, World};

use crate::CHANNEL_1836;

/// The bounds for one country in every period of [`PERIODS`].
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

impl Targets {
    /// In the order of [`Results`].
    fn bounds(&self) -> [(&'static str, RangeInclusive<f64>); 4] {
        [
            ("weeks of spending in the treasury", self.treasury.clone()),
            ("years of revenue owed", self.debt.clone()),
            ("of its revenue spent on interest", 0.0..=self.interest),
            ("of base prices paid", self.prices.clone()),
        ]
    }
}

/// New Year's Days between which everything is averaged.
const PERIODS: [i32; 4] = [1836, 1866, 1906, 1914];
/// Whose player does nothing.
const PLAYED: [&str; 4] = ["britain", "france", "prussia", "nobody"];
const SEEDS: usize = 20;
/// Campaigns that may miss a target, of all of them.
const MOST_MISSES: usize = 2;
/// By how much of a bound they may miss it.
const LEEWAY: f64 = 0.10;
/// The most of all money that a treasury may hold on average, in every campaign.
const MOST_IN_A_TREASURY: f64 = 0.10;

/// By period, country, and target.
type Results = [[[f64; 4]; 3]; 3];

/// Every campaign runs once, for the test of its seed and for the one of all.
static CAMPAIGNS: [[OnceLock<Results>; SEEDS]; PLAYED.len()] =
    [const { [const { OnceLock::new() }; SEEDS] }; PLAYED.len()];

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

    /// In the order of [`Targets::bounds`].
    fn results(&self) -> [f64; 4] {
        let average = |sum: f64| sum / self.weeks;
        [
            average(self.treasury),
            average(self.debt),
            self.interest / self.revenue,
            average(self.prices),
        ]
    }
}

/// Every target that a country with a `leeway` misses by more than that share of its bound.
fn missed(results: &Results, leeway: impl Fn(&str) -> Option<f64>) -> Vec<String> {
    let mut missed = Vec::new();
    for (period, results) in PERIODS.windows(2).zip(results) {
        for (targets, results) in TARGETS.iter().zip(results) {
            let Some(leeway) = leeway(targets.country) else {
                continue;
            };
            for ((what, bounds), value) in targets.bounds().iter().zip(results) {
                let (least, most) = (bounds.start(), bounds.end());
                if !(least * (1.0 - leeway)..=most * (1.0 + leeway)).contains(value) {
                    let (from, until, country) = (period[0], period[1], targets.country);
                    missed.push(format!("{from}-{until} {country}: {value:.3} {what}"));
                }
            }
        }
    }
    missed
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

fn results(played: &str, seed: usize) -> &'static Results {
    let row = PLAYED.iter().position(|name| *name == played);
    let row = row.expect("it is one of those played");
    CAMPAIGNS[row][seed].get_or_init(|| run(played, seed as u64))
}

/// No campaign misses a target by much. A country that never acts may be down to one province by
/// 1914, so its own results only count in [`check_all`].
pub fn check(played: &str, seed: usize) {
    let leeway = |country: &str| (country != played).then_some(LEEWAY);
    let missed = missed(results(played, seed), leeway);
    assert!(missed.is_empty(), "seed {seed}: {}", missed.join("; "));
}

/// The average over all seeds meets every target, and so do all campaigns but a few.
pub fn check_all() {
    let exact = |_: &str| Some(0.0);
    let (mut failed, mut misses) = (Vec::new(), Vec::new());
    for played in PLAYED {
        let mut averages = Results::default();
        for seed in 0..SEEDS {
            let results = results(played, seed);
            let sums = averages.iter_mut().flatten().flatten();
            for (sum, value) in sums.zip(results.iter().flatten().flatten()) {
                *sum += value / SEEDS as f64;
            }
            let missed = missed(results, exact);
            if !missed.is_empty() {
                misses.push(format!("{played} {seed}: {}", missed.join("; ")));
            }
        }
        let missed = missed(&averages, exact).into_iter();
        failed.extend(missed.map(|what| format!("{played} on average: {what}")));
    }
    println!("missed a target: {misses:#?}");
    assert!(failed.is_empty(), "{failed:#?}");
    assert!(misses.len() <= MOST_MISSES, "{misses:#?}");
}

/// `played` is a country whose player does nothing, or nobody.
fn run(played: &str, seed: u64) -> Results {
    let mut defs = (**CHANNEL_1836).clone();
    let chosen = defs.scenario.choose_player(played);
    chosen.expect("it is a country, or nobody");
    let countries = TARGETS.map(|targets| {
        let mut countries = defs.scenario.countries.ids();
        let found = countries.find(|id| defs.scenario.countries[*id].key == targets.country);
        found.expect("the scenario has it")
    });
    let mut world = World::new(Arc::new(defs), seed);
    let mut results = Results::default();
    for (results, until) in results.iter_mut().zip(&PERIODS[1..]) {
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
        for ((results, sums), country) in results.iter_mut().zip(&sums).zip(countries) {
            *results = sums.results();
            let share = sums.treasury_of_all / sums.weeks;
            let key = &world.defs().scenario.countries[country].key;
            assert!(
                share <= MOST_IN_A_TREASURY,
                "seed {seed}: {key} holds {share:.3} of all money until {until}"
            );
        }
    }
    let debts = countries.map(|country| world.state().countries.debt[country].bankruptcies);
    assert_eq!(debts, [0; 3], "seed {seed}: bankruptcies");
    results
}
