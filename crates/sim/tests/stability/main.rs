//! Fifty years for each of twenty seeds, checked every week: with a player who does nothing, and
//! with one who never rests. How companies grow, and what a tax on their profits does. And how well everyone lives until 1914, from what, and what states and
//! banks owe by then. Each seed is a test of its own, so a failure names it.
//!
//! `cargo test --profile qa -p sim --test stability`

mod budgets;
mod companies;
mod crises;
mod earth;
mod earth_budgets;
mod earth_debts;
mod earth_opening;
mod earth_targets;
mod earth_three_years;
mod livings;
mod occupations;
mod player;
mod prosperity;
mod tech_eras;
mod watch;
mod world_scale;

use std::path::Path;
use std::sync::{Arc, LazyLock};

use defs::Defs;
use sim::{CommandLog, World};
use watch::Watch;

const YEARS: u16 = 50;

static CHANNEL_1836: LazyLock<Arc<Defs>> = LazyLock::new(|| {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/north_atlantic");
    Arc::new(defs::load_defs(&data).expect("data/ is valid"))
});

/// Run to New Year's Day `years` after the start of the campaign, with every Monday's orders from
/// `play`. The date and seed of the first unsound week end the test.
fn run(world: &mut World, watch: &Watch, years: u16, play: impl Fn(&mut World)) {
    let end = world.defs().scenario.start.plus_years(years);
    while world.state().date < end {
        if world.state().days_elapsed.is_multiple_of(7) {
            play(world);
        }
        world.tick_day();
        let state = world.state();
        if state.days_elapsed.is_multiple_of(7) || state.date == end {
            if let Err(problem) = watch.check(state) {
                panic!("seed {}, {}: {problem}", state.seed, state.date);
            }
        }
    }
}

/// Nobody at the helm of Britain, as in `cli --years 50`.
fn idle(seed: u64) {
    let mut world = World::new(Arc::clone(&CHANNEL_1836), seed);
    let watch = Watch::new(&world);
    run(&mut world, &watch, YEARS, |_| {});
}

/// A save from the middle of the campaign and the command log both lead to the same end.
fn restless(seed: u64) {
    let defs = Arc::clone(&CHANNEL_1836);
    let mut world = World::new(Arc::clone(&defs), seed);
    let watch = Watch::new(&world);
    run(&mut world, &watch, YEARS / 2, player::play);
    let mut resumed = World::load(&world.save()).expect("a fresh save loads");
    assert_eq!(resumed, world, "seed {seed}: the save lost something");
    for world in [&mut world, &mut resumed] {
        run(world, &watch, YEARS, player::play);
    }
    let end = world.state_hash();
    assert_eq!(resumed.state_hash(), end, "seed {seed}: the save diverged");

    let given = world.state().commands.len();
    // Of 2,609 weeks, few go by without an order that the rules allow.
    assert!(given > 2_000, "seed {seed}: only {given} commands");
    let bytes = world.command_log().to_bytes();
    let log = CommandLog::from_bytes(&bytes).expect("a fresh log is readable");
    let replayed = log.replay(defs);
    let replayed = replayed.unwrap_or_else(|error| panic!("seed {seed}: {error}"));
    assert_eq!(replayed.state_hash(), end, "seed {seed}: the replay");
}

macro_rules! seeds {
    ($($name:ident = $seed:literal,)*) => {
        mod fifty_idle_years_stay_sound {
            $(#[test] fn $name() { super::idle($seed); })*
        }
        mod idle_countries_prosper_until_1914 {
            $(#[test] fn $name() { crate::prosperity::check($seed); })*
        }
        mod budgets_hold_until_1914_with_an_idle_britain {
            $(#[test] fn $name() { crate::budgets::check("britain", $seed); })*
        }
        mod budgets_hold_until_1914_with_an_idle_france {
            $(#[test] fn $name() { crate::budgets::check("france", $seed); })*
        }
        mod budgets_hold_until_1914_with_an_idle_prussia {
            $(#[test] fn $name() { crate::budgets::check("prussia", $seed); })*
        }
        mod budgets_hold_until_1914_if_nobody_plays {
            $(#[test] fn $name() { crate::budgets::check("nobody", $seed); })*
        }
        mod fifty_restless_years_stay_sound_and_repeat_exactly {
            $(#[test] fn $name() { super::restless($seed); })*
        }
        mod seventy_eight_years_reach_era_four_without_deflation {
            $(#[test] fn $name() { crate::tech_eras::check_seed($seed); })*
        }
    };
}

/// Shares its campaigns with the tests of each seed.
#[test]
fn budgets_hold_until_1914_on_average() {
    budgets::check_all();
}

/// Shares them too.
#[test]
fn people_keep_their_work_and_their_standard_of_living_until_1914_on_average() {
    livings::check_all();
}

/// And these.
#[test]
fn rivals_come_into_conflict_until_1914_if_nobody_plays() {
    crises::check();
}

seeds! {
    seed_00 = 0,
    seed_01 = 1,
    seed_02 = 2,
    seed_03 = 3,
    seed_04 = 4,
    seed_05 = 5,
    seed_06 = 6,
    seed_07 = 7,
    seed_08 = 8,
    seed_09 = 9,
    seed_10 = 10,
    seed_11 = 11,
    seed_12 = 12,
    seed_13 = 13,
    seed_14 = 14,
    seed_15 = 15,
    seed_16 = 16,
    seed_17 = 17,
    seed_18 = 18,
    seed_19 = 19,
}
