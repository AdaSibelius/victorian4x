//! Runs the real binary on the test fixture.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::Arc;

use common::temp_file;
use defs::{load_defs, CountryId, TechId, WorldCommand};
use sim::World;

const FIXTURE: &str = "../defs/tests/fixtures/valid";

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE)
}

fn cli(args: &[&str]) -> Output {
    common::cli(FIXTURE, args)
}

fn state_hash(args: &[&str]) -> String {
    common::state_hash(&cli(args))
}

fn failure(args: &[&str]) -> String {
    let output = cli(args);
    assert!(!output.status.success(), "{output:?}");
    assert!(output.stdout.is_empty(), "a failed run prints no hash");
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn repeated_runs_and_the_replay_print_the_same_hash() {
    let log = temp_file("repeat.log");
    let log = log.to_str().expect("the path is UTF-8");
    let recorded = state_hash(&["--years", "10", "--seed", "42", "--record", log]);
    assert_eq!(state_hash(&["--years", "10", "--seed", "42"]), recorded);
    assert_eq!(state_hash(&["--replay", log]), recorded);
    assert_ne!(state_hash(&["--years", "10", "--seed", "43"]), recorded);
}

#[test]
fn a_log_with_commands_replays_to_the_hash_of_the_original_run() {
    let defs = Arc::new(load_defs(&data_dir()).expect("the fixture is valid"));
    let mut world = World::new(defs, 42);
    let mut without_commands = world.clone();
    let command = WorldCommand::SetResearch {
        country: CountryId(1),
        tech: TechId(2),
    };
    world.submit(command).expect("France may research drill");
    for _ in 0..400 {
        world.tick_day();
        without_commands.tick_day();
    }
    let log = temp_file("commands.log");
    fs::write(&log, world.command_log().to_bytes()).expect("test directory is writable");
    let replayed = state_hash(&["--replay", log.to_str().expect("the path is UTF-8")]);
    assert_eq!(replayed, world.state_hash().to_string());
    assert_ne!(replayed, without_commands.state_hash().to_string());
}

#[test]
fn a_run_covers_whole_calendar_years() {
    let output = cli(&["--years", "10", "--seed", "42"]);
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    // 1836, 1840, and 1844 are leap years: 10 * 365 + 3.
    assert!(stdout.contains("days:       3653\n"), "{stdout}");
    assert!(stdout.contains("end date:   1 Jan 1846\n"), "{stdout}");
}

#[test]
fn problems_are_explained_without_printing_a_hash() {
    let not_a_log = data_dir().join("goods.ron");
    let not_a_log = not_a_log.to_str().expect("the path is UTF-8");
    assert!(failure(&["--replay", not_a_log]).contains("this is not a command log"));
    assert!(failure(&["--replay", "no/such.log"]).contains("no/such.log"));
    assert!(failure(&["--years", "10"]).contains("usage:"));

    let output = Command::new(env!("CARGO_BIN_EXE_cli"))
        .args(["--data", "no/such/dir", "--years", "1", "--seed", "1"])
        .output()
        .expect("the cli starts");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("cannot read no/such/dir/goods.ron"),
        "{stderr}"
    );
}

#[test]
fn another_country_can_be_played_and_its_log_replays_with_the_same_one() {
    let log = temp_file("france.log");
    let log = log.to_str().expect("the path is UTF-8");
    let run = ["--years", "1", "--seed", "42", "--play"];
    let with = |player, more: &[&'static str]| [&run[..], &[player], more].concat();
    let mut recorded = with("france", &[]);
    recorded.extend(["--record", log]);
    let french = state_hash(&recorded);
    assert_eq!(state_hash(&["--replay", log, "--play", "france"]), french);
    // A log belongs to the definitions of its run, and who plays is part of them.
    let error = failure(&["--replay", log]);
    assert!(error.contains("definitions"), "{error}");
    // On the fixture nobody notices who waits, but nobody at all is a choice too.
    state_hash(&with("nobody", &[]));
    let error = failure(&with("spain", &[]));
    assert!(
        error.contains("spain") && error.contains("britain, france"),
        "{error}"
    );
}
