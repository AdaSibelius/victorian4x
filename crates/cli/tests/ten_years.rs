//! Gate #2 of the design brief, on the shipped scenario: repeating or replaying
//! `cli --years 10 --seed 42` leads to the same hash (`full-size`), while wall-clock timing budgets
//! and the ADR-053 budgets for a world of 2,500 nodes and 6,000 links run in `perf-cli`.
//!
//! `cargo test --profile qa -p cli --test ten_years`
//! `cargo test --profile qa -p cli --test ten_years -- --ignored`

mod common;
#[path = "../../sim/tests/common/world_scale.rs"]
mod world_scale;

use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{cli, state_hash, temp_file};
use sim::World;

const DATA: &str = "../../data/north_atlantic";
const LIMIT: Duration = Duration::from_secs(2);
/// Speed 5 runs 240 days a second.
const QUIET_DAY: Duration = Duration::from_micros(1_000_000 / 240);
/// Speed 2 runs three days a second.
const WEEK: Duration = Duration::from_millis(7_000 / 3);

#[test]
fn ten_years_repeat_and_replay_to_the_same_hash() {
    let log = temp_file("ten_years.log");
    let log = log.to_str().expect("the path is UTF-8");
    let run = ["--years", "10", "--seed", "42"];
    let hash = state_hash(&cli(DATA, &run));

    let recorded = cli(DATA, &[&run[..], &["--record", log]].concat());
    assert_eq!(state_hash(&recorded), hash);
    assert_eq!(state_hash(&cli(DATA, &["--replay", log])), hash);
}

#[test]
#[ignore = "perf: the stage `perf-cli` of the perf tier runs it"]
fn ten_years_take_less_than_two_seconds() {
    let started = Instant::now();
    let output = cli(DATA, &["--years", "10", "--seed", "42"]);
    let elapsed = started.elapsed();
    let _ = state_hash(&output);
    assert!(elapsed < LIMIT, "it took {elapsed:?}");
}

/// Goods and people take some weeks to spread, so the first ones do not count.
#[test]
#[ignore = "perf: the stage `perf-cli` of the perf tier runs it"]
fn a_world_of_full_size_keeps_to_its_budgets() {
    let defs = Arc::new(world_scale::world_scale_defs());
    let size = (defs.scenario.nodes.len(), defs.scenario.links.len());
    assert_eq!(size, (world_scale::NODES, world_scale::LINKS));
    let mut world = World::new(defs, 42);
    let (mut quiet, mut weeks) = (Vec::new(), Vec::new());
    while world.state().days_elapsed < 7 * 8 {
        let monday = Instant::now();
        for day in 1..=7 {
            let morning = Instant::now();
            world.tick_day();
            if day < 7 && world.state().days_elapsed > 7 * 4 {
                quiet.push(morning.elapsed());
            }
        }
        weeks.push(monday.elapsed());
    }
    let median = |mut times: Vec<Duration>| {
        times.sort_unstable();
        times[times.len() / 2]
    };
    let (quiet, week) = (median(quiet), median(weeks.split_off(4)));
    println!("a quiet day takes {quiet:?}, a week {week:?}");
    assert!(quiet < QUIET_DAY, "a quiet day takes {quiet:?}");
    assert!(week < WEEK, "a week takes {week:?}");
}
