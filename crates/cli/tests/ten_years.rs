//! Gate #2 of the design brief, on the shipped scenario: repeating or replaying
//! `cli --years 10 --seed 42` leads to the same hash, and `cli --measure` judges campaigns too long for
//! `cargo test` (`full-size`), while wall-clock timing budgets
//! and the ADR-053 budgets for a world of 2,500 nodes and 6,000 links run in `perf-cli`.
//!
//! `cargo test --profile qa -p cli --test ten_years`
//! `cargo test --profile qa -p cli --test ten_years -- --ignored`

mod common;
#[path = "../../sim/tests/common/world_scale.rs"]
mod world_scale;

use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{cli, state_hash, temp_file};
use serde_json::Value;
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

/// Targets count once a campaign covers their first thirty years. Treasuries that aim for three years
/// of debt miss them.
#[test]
fn measured_campaigns_are_judged_together() {
    let run = "--years 30 --seeds 0-1 --play nobody --set budget.automation.debt_years=3";
    let output = Command::new(env!("CARGO_BIN_EXE_cli"))
        .args(["--measure", "--data"])
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join(DATA))
        .args(run.split(' '))
        .output()
        .expect("the cli starts");
    let report: Value = serde_json::from_slice(&output.stdout).expect("it prints JSON");
    let campaigns = report["campaigns"].as_array().expect("a list");
    let rows = campaigns
        .iter()
        .flat_map(|campaign| campaign["budgets"].as_array().expect("a list"));
    let debts = rows.filter(|row| row["country"] == "britain");
    let debts: Vec<f64> = debts.filter_map(|row| row["debt_years"].as_f64()).collect();
    assert_eq!(debts.len(), 2, "one period in each of two campaigns");
    let average = (debts[0] + debts[1]) / 2.0;
    let words = format!("1836-1866 britain: {average:.3} years of revenue owed");
    let missed = report["missed_together"]["nobody"].as_array();
    assert!(missed.expect("a list").contains(&words.into()), "{report}");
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
