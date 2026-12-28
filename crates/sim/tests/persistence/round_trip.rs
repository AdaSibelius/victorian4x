//! Saves and command logs, including the fixtures of every shipped version.

#[path = "common/campaign.rs"]
mod campaign;
mod common;

use std::sync::Arc;

use campaign::{campaign, research, DRILL, FRANCE, HOT_BLAST, PUDDLING};
use common::{fixture_defs, run, BRITAIN};
use defs::{BuildingId, BuildingTypeId, Date, Defs, GoodId, MethodId, NodeId, PopId, WorldCommand};
use sim::{CommandLog, FormatError, ReplayError, World};

/// `campaign(fixture_defs(), 42)`, written when each format was at version 1. Never regenerate.
/// Rules have changed since, so today the same campaign ends in another state.
const SAVE_V1: &[u8] = include_bytes!("fixtures/save_v1.bin");
/// `building_campaign()`, written when saves were at version 2. Never regenerate.
const SAVE_V2: &[u8] = include_bytes!("fixtures/save_v2.bin");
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
fn a_version_1_save_gains_a_working_economy() {
    let mut world = World::load(SAVE_V1).expect("version 1 saves stay readable");
    let state = world.state();
    // The coal mine at Paris: 500 laborers a week for four weeks, at the wage that pays for
    // 3 grain and 0.5 coal per 1,000 people when 12% of them work (the built-in economy).
    let wage = (3.0 * 20.0 + 0.5 * 10.0) / 1000.0 / 0.12;
    let cash = state.buildings.cash[BuildingId(2)];
    assert!((cash - 4.0 * 500.0 * wage).abs() < 1e-6, "{cash}");
    assert_eq!(state.pops.size[PopId(2)], 90_000.0);
    run(&mut world, 7);
    let coal = world.explain_output(BuildingId(2), GoodId(1), None);
    assert!((coal - 30.0).abs() < 1e-6, "{coal}");
}

#[test]
fn a_version_1_command_log_is_readable_but_not_replayed_on_other_rules() {
    // ADR-015: a log replays only on the definitions and rules it was recorded with. Those
    // of version 1 had no economy.
    let log = CommandLog::from_bytes(COMMAND_LOG_V1).expect("version 1 logs stay readable");
    let saved = World::load(SAVE_V1).expect("version 1 saves stay readable");
    let replayed = log.replay(saved.defs().clone());
    assert_eq!(replayed, Err(ReplayError::OtherDefinitions));
}

/// 100 days with a level under construction, another queued, and a method switch under way.
fn building_campaign() -> World {
    let mut defs = (*fixture_defs()).clone();
    defs.buildings[BuildingTypeId(0)].methods.push(MethodId(1));
    // Clerks, so that the ironworks at Wigan runs.
    let mut clerks = defs.scenario.pops[0].clone();
    clerks.node = NodeId(1);
    defs.scenario.pops.push(clerks);
    let mut world = World::new(Arc::new(defs), 42);
    let (country, node) = (BRITAIN, NodeId(1));
    let build = |building| WorldCommand::Build {
        country,
        node,
        building,
    };
    let switch = WorldCommand::SetMethod {
        country,
        building: BuildingId(0),
        method: MethodId(1),
    };
    for command in [build(BuildingTypeId(1)), build(BuildingTypeId(0)), switch] {
        assert_eq!(world.submit(command), Ok(()));
    }
    run(&mut world, 100);
    world
}

#[test]
fn a_campaign_with_construction_and_a_method_switch_survives_saving_and_replay() {
    let mut original = building_campaign();
    let mut loaded = World::load(&original.save()).expect("a fresh save loads");
    assert_eq!(loaded, original);
    run(&mut original, 300);
    run(&mut loaded, 300);
    assert_eq!(loaded.state_hash(), original.state_hash());
    let log = original.command_log();
    assert_eq!(log.replay(original.defs().clone()), Ok(original));
}

#[test]
fn a_version_2_save_loads_with_its_economy() {
    let world = World::load(SAVE_V2).expect("version 2 saves stay readable");
    let state = world.state();
    assert_eq!((state.days_elapsed, state.seed), (100, 42));
    assert_eq!(state.commands.len(), 3);
    let queue = &state.nodes.projects[NodeId(1)];
    assert_eq!(queue.len(), 2);
    assert_eq!(queue[0].building_type, BuildingTypeId(1));
    assert!((1..180).contains(&queue[0].days_worked));
    assert_eq!(queue[1].days_worked, 0);
    assert_eq!(world.defs().economy.labor.workforce_share, 0.2);
    // The site and the mine wanted 50 iron of the first week's 22, and got 44% of it each.
    // The second week's 22 were for the other 28. The mine then ran out of money, with
    // 8.8 + 11.2 * 22 / 28 of the 20 iron it needs to switch.
    let mine = BuildingId(0);
    assert_eq!(state.buildings.pending[mine], Some(MethodId(1)));
    let buffered = state.buildings.buffer[mine][GoodId(2)];
    assert!((buffered - 17.6).abs() < 1e-6, "{buffered}");
    let treasury = state.countries.treasury[BRITAIN];
    assert!((world.explain_treasury(BRITAIN, None) - treasury).abs() < 0.01);
}
