//! Multi-seed headless stability and first-decade targets on the full 1836–1914 Earth map (#17).
//!
//! Runs directly against `data/` (2,500 nodes, ~6,145 links, 56 countries, 50 goods). Preserved
//! 78-year × 20-seed `#41`/`#45`/`#46` suites stay on `data/north_atlantic/`; the targets of
//! `#81` for the opening are in `earth_opening`.

use std::path::Path;
use std::sync::{Arc, LazyLock};

use defs::{Date, Defs, LawEffect};
use sim::{CommandLog, State, World};

use crate::earth_budgets::Budgets;
use crate::earth_debts::assert_debts;
use crate::earth_opening::Opening;
use crate::earth_targets::{assert_targets, resolve_great_powers, sample_month, sample_week, Acc};
use crate::earth_three_years::ThreeYears;

const COIN_ROUNDING: f64 = 1e-1;
const MOST_IN_A_TREASURY: f64 = 0.10;

static EARTH_1836: LazyLock<Arc<Defs>> = LazyLock::new(|| {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    Arc::new(defs::load_defs(&data).expect("data/ Earth scenario is valid"))
});

fn total_money(state: &State) -> f64 {
    let treasuries: f64 = state.countries.treasury.iter().sum();
    let firms: f64 = state.buildings.cash.iter().sum();
    let pops: f64 = state.pops.wealth.iter().sum();
    let owners: f64 = state
        .nodes
        .projects
        .iter()
        .flatten()
        .filter_map(|p| p.purse)
        .sum();
    let companies: f64 = state.companies.cash.iter().sum();
    treasuries + firms + companies + pops + owners
}

fn total_coin(state: &State) -> f64 {
    let notes: f64 = state
        .countries
        .bank
        .iter()
        .map(|b| b.notes_before + b.notes_issued)
        .sum();
    total_money(state) - notes
}

fn check_invariants(state: &State, defs: &Defs, initial_coin: f64, seed: u64) {
    let diff = (total_coin(state) - initial_coin).abs();
    assert!(
        diff < COIN_ROUNDING,
        "seed {seed}, {}: coin drift {diff}",
        state.date
    );
    let money = total_money(state);
    for c in state.countries.treasury.ids() {
        let tr = state.countries.treasury[c];
        assert!(
            tr.is_finite() && tr >= -1e-3,
            "seed {seed}: treasury {c:?}={tr}"
        );
        assert!(
            tr / money <= MOST_IN_A_TREASURY,
            "seed {seed}: {c:?} hoards money"
        );
    }
    let check_emancipation = !state.date.is_first_of_month();
    for p in state.pops.node.ids() {
        let size = state.pops.size[p];
        let unpaid = state.pops.unpaid[p].wages_due;
        assert!(size.is_finite() && size >= 0.0);
        assert!(unpaid.is_finite() && unpaid >= 0.0);
        if check_emancipation {
            if let Some(c) = state.nodes.owner[state.pops.node[p]] {
                let legal = matches!(
                    defs.governance.laws[state.countries.laws[c].labor].effect,
                    LawEffect::Labor { slavery: true }
                );
                let held = state.pops.enslaved[p] && size > 0.0;
                assert!(
                    legal || (!held && unpaid == 0.0),
                    "seed {seed}, {}: free {} had held={held} unpaid={unpaid}",
                    state.date,
                    defs.scenario.countries[c].key,
                );
            }
        }
    }
    assert!(state
        .nodes
        .market
        .iter()
        .all(|m| m.price.iter().all(|p| p.is_finite() && *p > 0.0)));
}

pub fn check(seed: u64, years: u16) {
    let defs = Arc::clone(&EARTH_1836);
    let gps = resolve_great_powers(&defs);
    let mut world = World::new(Arc::clone(&defs), seed);
    let initial_coin = total_coin(world.state());
    let end = Date::new(1836 + i32::from(years), 1, 1).expect("New Year");
    let mut acc = [Acc::default(); 8];
    let mut opening = Opening::new(&world, &gps, years);
    let mut budgets = Budgets::new(&world);
    let mut three_years = ThreeYears::new(&world);

    while world.state().date < end {
        world.tick_day();
        opening.day_passed(&world);
        budgets.day_passed(&world);
        three_years.day_passed(&world);
        let state = world.state();
        if state.date.is_first_of_month() {
            sample_month(state, &gps, &mut acc);
        }
        if state.days_elapsed.is_multiple_of(7) {
            check_invariants(state, &defs, initial_coin, seed);
            if state.days_elapsed >= 14 {
                sample_week(&world, &defs, &gps, &mut acc);
            }
        }
    }

    let state = world.state();
    for c in defs.scenario.countries.ids() {
        let key = &defs.scenario.countries[c].key;
        assert_eq!(
            state.countries.debt[c].bankruptcies, 0,
            "seed {seed}: {key} bankrupt"
        );
    }

    budgets.assert_starting_budgets(&world, seed);
    three_years.assert_targets(&world, seed);
    assert_targets(seed, &acc);
    opening.assert_targets(&world, seed);
    assert_debts(&world, &budgets, seed);
}

#[test]
fn earth_save_and_replay_repeat_exactly() {
    let defs = Arc::clone(&EARTH_1836);
    let mut world = World::new(Arc::clone(&defs), 42);
    for _ in 0..21 {
        world.tick_day();
    }
    let mut resumed = World::load(&world.save()).expect("Earth save loads");
    for w in [&mut world, &mut resumed] {
        for _ in 0..21 {
            w.tick_day();
        }
    }
    let end = world.state_hash();
    assert_eq!(resumed.state_hash(), end, "Earth save diverged");
    let log = CommandLog::from_bytes(&world.command_log().to_bytes()).expect("log reads");
    assert_eq!(log.replay(defs).expect("replay").state_hash(), end);
}

#[test]
fn earth_seed_00() {
    check(0, 1);
}

#[test]
fn earth_seed_01() {
    check(1, 1);
}

#[test]
fn earth_seed_02() {
    check(2, 1);
}

/// What the first years do to industry and to serfdom takes three of them.
#[test]
fn earth_seed_42() {
    check(42, 3);
}
