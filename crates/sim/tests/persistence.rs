//! Saves and command logs, including the fixtures of every shipped version.

mod common;

use std::sync::Arc;

use common::{campaign, fixture_defs, research, run, BRITAIN, DRILL, FRANCE, HOT_BLAST, PUDDLING};
use defs::{Date, Defs, NodeId};
use sim::{CommandLog, FormatError, ReplayError, World};

/// `campaign(fixture_defs(), 42)`, written when each format was at version 1. Never regenerate.
const SAVE_V1: &[u8] = include_bytes!("fixtures/save_v1.bin");
const COMMAND_LOG_V1: &[u8] = include_bytes!("fixtures/command_log_v1.bin");

#[test]
fn a_loaded_save_continues_exactly_like_the_original() {
    let mut original = campaign(fixture_defs(), 7);
    let mut loaded = World::load(&original.save()).expect("a fresh save loads");
    assert_eq!(loaded, original);
    // Covers the command that was still waiting when the game was saved.
    run(&mut original, 400);
    run(&mut loaded, 400);
    assert_eq!(loaded.state().countries.research[BRITAIN], Some(DRILL));
    assert_eq!(loaded.state_hash(), original.state_hash());
}

#[test]
fn a_replayed_command_log_reaches_the_recorded_state() {
    let defs = fixture_defs();
    for seed in 0..20 {
        let original = campaign(defs.clone(), seed);
        let bytes = original.command_log().to_bytes();
        let log = CommandLog::from_bytes(&bytes).expect("a fresh log is readable");
        let replayed = log.replay(defs.clone()).expect("the replay matches");
        assert_eq!(replayed, original, "seed {seed}");
    }
}

#[test]
fn a_log_taken_from_a_loaded_save_still_covers_the_whole_campaign() {
    let defs = fixture_defs();
    let mut world = World::load(&campaign(defs.clone(), 3).save()).expect("a fresh save loads");
    run(&mut world, 10);
    let replayed = world
        .command_log()
        .replay(defs)
        .expect("the replay matches");
    assert_eq!(replayed.state_hash(), world.state_hash());
}

#[test]
fn a_log_does_not_replay_on_other_definitions() {
    let log = campaign(fixture_defs(), 42).command_log();
    let other = Arc::new(Defs::empty(Date::CAMPAIGN_START));
    assert_eq!(log.replay(other), Err(ReplayError::OtherDefinitions));
}

#[test]
fn every_damaged_byte_and_every_truncation_is_detected() {
    let world = campaign(fixture_defs(), 42);
    let (save, log) = (world.save(), world.command_log().to_bytes());
    for length in 0..log.len() {
        assert!(CommandLog::from_bytes(&log[..length]).is_err(), "{length}");
    }
    for index in 0..log.len() {
        let mut damaged = log.clone();
        damaged[index] ^= 1;
        assert!(CommandLog::from_bytes(&damaged).is_err(), "byte {index}");
    }
    for index in 0..save.len() {
        let mut damaged = save.clone();
        damaged[index] ^= 1;
        assert!(World::load(&damaged).is_err(), "byte {index}");
    }
}

#[test]
fn other_kinds_of_file_and_newer_versions_are_named_as_such() {
    let world = campaign(fixture_defs(), 42);
    assert_eq!(
        World::load(&world.command_log().to_bytes()),
        Err(FormatError::WrongKind { expected: "save" })
    );
    // The version is the little-endian u32 after the four magic bytes.
    let mut newer = world.save();
    newer[4..8].copy_from_slice(&999_u32.to_le_bytes());
    assert!(matches!(
        World::load(&newer),
        Err(FormatError::UnsupportedVersion { found: 999, .. })
    ));
}

#[test]
fn a_version_1_save_loads_with_its_progress() {
    let world = World::load(SAVE_V1).expect("version 1 saves stay readable");
    let state = world.state();
    // 400 days after 1 Jan 1836, a leap year: 34 days into 1837.
    assert_eq!(state.date, Date::new(1837, 2, 4).expect("valid date"));
    assert_eq!((state.days_elapsed, state.seed), (400, 42));
    assert_eq!(*state.countries.treasury, [1_000_000.0, -50_000.0]);
    assert_eq!(*state.countries.research, [Some(HOT_BLAST), Some(PUDDLING)]);
    assert_eq!(state.nodes.owner[NodeId(1)], Some(BRITAIN));
    assert_eq!(state.commands.len(), 4);
    assert_eq!(state.commands[1].command, research(FRANCE, DRILL));
    assert_eq!(state.log.len(), 1);
    assert_eq!(world.defs().scenario.nodes[NodeId(3)].name, "Cape Outpost");
}

#[test]
fn a_version_1_command_log_repeats_the_run_it_recorded() {
    let log = CommandLog::from_bytes(COMMAND_LOG_V1).expect("version 1 logs stay readable");
    let saved = World::load(SAVE_V1).expect("version 1 saves stay readable");
    let replayed = log.replay(saved.defs().clone());
    assert_eq!(replayed, Ok(saved));
}
