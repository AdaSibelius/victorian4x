//! The operator's targets for treasuries, debts, and prices from 1836 to 1914 (issues #46 and #82,
//! ADR-064 and ADR-093): each country has to meet its own on average over all seeds, whoever is
//! played, while its treasury sets the rates. Single campaigns have wider ones, which a few may miss.

#[path = "../common/budget_targets.rs"]
mod budget_targets;

use std::sync::{Arc, OnceLock};

use budget_targets::{
    beyond_limits, missed, missed_on_average, money, Results, Sums, PERIODS, TARGETS,
};
use defs::Date;
use sim::World;

use crate::livings::{self, Courses};
use crate::CHANNEL_1836;

/// Whose player does nothing.
pub const PLAYED: [&str; 4] = ["britain", "france", "prussia", "nobody"];
pub const SEEDS: usize = 20;
/// Campaigns that may miss a target of their own, of all of them. Rivals who lose provinces in a
/// crisis owe more for years.
const MOST_MISSES: usize = 4;
/// The most of all money that a treasury may hold on average, in every campaign.
const MOST_IN_A_TREASURY: f64 = 0.10;

/// What became of a whole campaign.
pub struct Campaign {
    budgets: Results,
    pub courses: Courses,
    pub crises: usize,
}

/// Every campaign runs once, for the test of its seed and for those of all, here, in `livings`, and
/// in `crises`.
static CAMPAIGNS: [[OnceLock<Campaign>; SEEDS]; PLAYED.len()] =
    [const { [const { OnceLock::new() }; SEEDS] }; PLAYED.len()];

pub fn campaign(played: &str, seed: usize) -> &'static Campaign {
    let row = PLAYED.iter().position(|name| *name == played);
    let row = row.expect("it is one of those played");
    CAMPAIGNS[row][seed].get_or_init(|| run(played, seed as u64))
}

/// No country that acts drowns in debt, and none goes bankrupt or hoards money, which [`run`] checks.
pub fn check(played: &str, seed: usize) {
    let beyond = beyond_limits(played, &campaign(played, seed).budgets);
    assert!(beyond.is_empty(), "seed {seed}: {}", beyond.join("; "));
}

/// The average over all seeds meets every target, and all campaigns but a few meet their own.
pub fn check_all() {
    let (mut failed, mut misses) = (Vec::new(), Vec::new());
    for played in PLAYED {
        let campaigns: Vec<Results> = (0..SEEDS)
            .map(|seed| campaign(played, seed).budgets.clone())
            .collect();
        for (seed, results) in campaigns.iter().enumerate() {
            let missed = missed(results);
            if !missed.is_empty() {
                misses.push(format!("{played} {seed}: {}", missed.join("; ")));
            }
        }
        let missed = missed_on_average(&campaigns).into_iter();
        failed.extend(missed.map(|what| format!("{played} on average: {what}")));
    }
    println!("missed a target: {misses:#?}");
    assert!(failed.is_empty(), "{failed:#?}");
    assert!(misses.len() <= MOST_MISSES, "{misses:#?}");
}

/// `played` is a country whose player does nothing, or nobody.
fn run(played: &str, seed: u64) -> Campaign {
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
    for until in &PERIODS[1..] {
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
        results.push(sums.map(|sums| sums.figures()));
        for (sums, country) in sums.iter().zip(countries) {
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
    Campaign {
        budgets: results,
        courses: lives.finish(&world),
        crises: world.state().diplomacy.wars.len(),
    }
}
