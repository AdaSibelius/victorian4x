//! The operator's targets for treasuries, debts, and prices from 1836 to 1914 (issue #46, ADR-064):
//! each country has to meet its own on average over all seeds, whoever is played, while its treasury
//! sets the rates. A few campaigns may miss one, by a little.

#[path = "../common/budget_targets.rs"]
mod budget_targets;

use std::sync::{Arc, OnceLock};

use budget_targets::{money, Figures, Sums, PERIODS, TARGETS};
use defs::Date;
use sim::World;

use crate::livings::{self, Courses};
use crate::CHANNEL_1836;

/// Whose player does nothing.
pub const PLAYED: [&str; 4] = ["britain", "france", "prussia", "nobody"];
pub const SEEDS: usize = 20;
/// Campaigns that may miss a target, of all of them.
const MOST_MISSES: usize = 2;
/// By how much of a bound they may miss it.
const LEEWAY: f64 = 0.10;
/// The most of all money that a treasury may hold on average, in every campaign.
const MOST_IN_A_TREASURY: f64 = 0.10;

/// By period and country.
type Results = [[Figures; 3]; 3];

/// Every campaign runs once, for the test of its seed and for those of all, here and in `livings`.
static CAMPAIGNS: [[OnceLock<(Results, Courses)>; SEEDS]; PLAYED.len()] =
    [const { [const { OnceLock::new() }; SEEDS] }; PLAYED.len()];

/// Every target that a country with a `leeway` misses by more than that share of its bound.
fn missed(results: &Results, leeway: impl Fn(&str) -> Option<f64>) -> Vec<String> {
    let mut missed = Vec::new();
    for (period, results) in PERIODS.windows(2).zip(results) {
        for (targets, figures) in TARGETS.iter().zip(results) {
            if let Some(leeway) = leeway(targets.country) {
                missed.extend(targets.missed(period, figures, leeway));
            }
        }
    }
    missed
}

pub fn campaign(played: &str, seed: usize) -> &'static (Results, Courses) {
    let row = PLAYED.iter().position(|name| *name == played);
    let row = row.expect("it is one of those played");
    CAMPAIGNS[row][seed].get_or_init(|| run(played, seed as u64))
}

/// No campaign misses a target by much. A country that never acts may be down to one province by
/// 1914, so its own results only count in [`check_all`].
pub fn check(played: &str, seed: usize) {
    let leeway = |country: &str| (country != played).then_some(LEEWAY);
    let missed = missed(&campaign(played, seed).0, leeway);
    assert!(missed.is_empty(), "seed {seed}: {}", missed.join("; "));
}

/// The average over all seeds meets every target, and so do all campaigns but a few.
pub fn check_all() {
    let exact = |_: &str| Some(0.0);
    let (mut failed, mut misses) = (Vec::new(), Vec::new());
    for played in PLAYED {
        let mut averages = Results::default();
        for seed in 0..SEEDS {
            let (results, _) = campaign(played, seed);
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
fn run(played: &str, seed: u64) -> (Results, Courses) {
    let mut defs = (**CHANNEL_1836).clone();
    let chosen = defs.scenario.choose_player(played);
    chosen.expect("it is a country, or nobody");
    let countries = TARGETS.map(|targets| {
        let mut countries = defs.scenario.countries.ids();
        let found = countries.find(|id| defs.scenario.countries[*id].key == targets.country);
        found.expect("the scenario has it")
    });
    let mut world = World::new(Arc::new(defs), seed);
    let mut lives = livings::Watch::new(&world);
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
            lives.add_week(&world);
            let money = money(state);
            for (sums, country) in sums.iter_mut().zip(countries) {
                sums.add_week(&world, country, money);
                // No credit, but for a rounding trace.
                let treasury = state.countries.treasury[country];
                assert!(treasury > -1e-3, "seed {seed}, {}: {treasury}", state.date);
            }
        }
        for ((results, sums), country) in results.iter_mut().zip(&sums).zip(countries) {
            *results = sums.figures();
            let share = sums.share_of_all_money();
            let key = &world.defs().scenario.countries[country].key;
            assert!(
                share <= MOST_IN_A_TREASURY,
                "seed {seed}: {key} holds {share:.3} of all money until {until}"
            );
        }
    }
    let debts = countries.map(|country| world.state().countries.debt[country].bankruptcies);
    assert_eq!(debts, [0; 3], "seed {seed}: bankruptcies");
    (results, lives.finish(&world))
}
