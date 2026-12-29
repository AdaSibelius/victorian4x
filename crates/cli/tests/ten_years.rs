//! Gate #2 of the design brief, on the shipped scenario: `cli --years 10 --seed 42` takes less than
//! two seconds, and repeating or replaying it leads to the same hash.
//!
//! `cargo test --profile qa -p cli --test ten_years`

mod common;

use std::time::{Duration, Instant};

use common::{cli, state_hash, temp_file};

const DATA: &str = "../../data";
const LIMIT: Duration = Duration::from_secs(2);

#[test]
fn ten_years_take_less_than_two_seconds_and_repeat_exactly() {
    let log = temp_file("ten_years.log");
    let log = log.to_str().expect("the path is UTF-8");
    let run = ["--years", "10", "--seed", "42"];
    let started = Instant::now();
    let output = cli(DATA, &run);
    let elapsed = started.elapsed();
    let hash = state_hash(&output);
    assert!(elapsed < LIMIT, "it took {elapsed:?}");

    let recorded = cli(DATA, &[&run[..], &["--record", log]].concat());
    assert_eq!(state_hash(&recorded), hash);
    assert_eq!(state_hash(&cli(DATA, &["--replay", log])), hash);
}
