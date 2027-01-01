//! Saves and command logs of the current version.

use std::sync::Arc;

use defs::{BuildingId, BuildingTypeId, Date, Defs, MethodId, NodeId, WorldCommand};
use sim::{CommandLog, FormatError, ReplayError, World};

use crate::arming::arming_campaign;
use crate::budgets::indebted_campaign;
use crate::campaign::{campaign, DRILL};
use crate::common::{fixture_defs, run, BRITAIN};
use crate::companies::incorporated_campaign;
use crate::crises::crisis_campaign;
use crate::debts::owing_campaign;
use crate::favors::favoring_campaign;
use crate::livings::living_campaign;
use crate::reforms::reforming_campaign;
use crate::rivals::rival_campaign;
use crate::terms_of_work::bound_campaign;
use crate::trading::{governed_campaign, trading_campaign};
use crate::warring::warring_campaign;

#[test]
fn a_loaded_save_continues_exactly_like_the_original() {
    let mut original = campaign(fixture_defs(), 7);
    let mut loaded = World::load(&original.save()).expect("a fresh save loads");
    assert_eq!(loaded, original);
    // Covers the command that was still waiting when the game was saved.
    run(&mut original, 400);
    run(&mut loaded, 400);
    assert!(loaded.state().countries.techs[BRITAIN].contains(&DRILL));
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
fn campaigns_with_work_under_way_survive_saving_and_replay() {
    let campaigns = [
        building_campaign(),
        trading_campaign(),
        governed_campaign(),
        reforming_campaign(),
        arming_campaign(),
        warring_campaign(),
        rival_campaign(),
        living_campaign(),
        bound_campaign(),
        indebted_campaign(),
        incorporated_campaign(),
        crisis_campaign(),
        owing_campaign(),
        favoring_campaign(),
    ];
    for mut original in campaigns {
        let mut loaded = World::load(&original.save()).expect("a fresh save loads");
        assert_eq!(loaded, original);
        run(&mut original, 300);
        run(&mut loaded, 300);
        assert_eq!(loaded.state_hash(), original.state_hash());
        let log = original.command_log();
        assert_eq!(log.replay(original.defs().clone()), Ok(original));
    }
}

/// Every version ever shipped, oldest first. Never regenerate one.
const SHIPPED: [&[u8]; 16] = [
    include_bytes!("../fixtures/save_v1.bin"),
    include_bytes!("../fixtures/save_v2.bin"),
    include_bytes!("../fixtures/save_v3.bin"),
    include_bytes!("../fixtures/save_v4.bin"),
    include_bytes!("../fixtures/save_v5.bin"),
    include_bytes!("../fixtures/save_v6.bin"),
    include_bytes!("../fixtures/save_v7.bin"),
    include_bytes!("../fixtures/save_v8.bin"),
    include_bytes!("../fixtures/save_v9.bin"),
    include_bytes!("../fixtures/save_v10.bin"),
    include_bytes!("../fixtures/save_v11.bin"),
    include_bytes!("../fixtures/save_v12.bin"),
    include_bytes!("../fixtures/save_v13.bin"),
    include_bytes!("../fixtures/save_v14.bin"),
    include_bytes!("../fixtures/save_v15.bin"),
    include_bytes!("../fixtures/save_v16.bin"),
];

#[test]
fn a_campaign_of_any_shipped_version_can_be_saved_again_without_loss() {
    for (version, shipped) in (1..).zip(SHIPPED) {
        let mut world = World::load(shipped).expect("old saves stay readable");
        let mut again = World::load(&world.save()).expect("a fresh save loads");
        assert_eq!(again, world, "version {version}");
        run(&mut world, 100);
        run(&mut again, 100);
        assert_eq!(again.state_hash(), world.state_hash(), "version {version}");
    }
}

#[test]
fn the_current_format_writes_the_bytes_that_were_shipped() {
    let shipped = SHIPPED[SHIPPED.len() - 1];
    let world = World::load(shipped).expect("the newest fixture is readable");
    // Otherwise the format changed, which takes a new version (ADR-015).
    assert!(world.save() == shipped, "version 16 is written differently");
}
