//! Building a world, giving it commands, and advancing it.

mod common;

use common::{campaign, fixture_defs, research, run, BRITAIN, DRILL, FRANCE, HOT_BLAST, PUDDLING};
use defs::{
    BuildingId, CountryId, Date, Interrupt, LinkId, LogEntry, MethodId, NodeId, PopId, TechId,
    TickSpeed,
};
use sim::{CommandRejection, World};

#[test]
fn a_new_world_matches_its_scenario() {
    let world = World::new(fixture_defs(), 42);
    let state = world.state();
    // Values from scenario.ron.
    assert_eq!(state.date, Date::CAMPAIGN_START);
    assert_eq!(*state.countries.treasury, [1_000_000.0, -50_000.0]);
    assert!(state.countries.techs[BRITAIN].contains(&PUDDLING));
    assert!(state.countries.techs[FRANCE].is_empty());
    assert_eq!(*state.countries.research, [None, None]);
    assert_eq!(state.nodes.owner[NodeId(2)], Some(FRANCE));
    assert_eq!(state.nodes.owner[NodeId(3)], None);
    assert_eq!(state.links.level[LinkId(0)], 2);
    assert_eq!(state.buildings.node[BuildingId(1)], NodeId(1));
    assert_eq!(state.buildings.method[BuildingId(1)], MethodId(1));
    assert_eq!(*state.buildings.level, [4, 2, 1]);
    assert_eq!(state.pops.size[PopId(2)], 90_000.0);
}

#[test]
fn a_year_of_ticks_raises_one_interrupt_on_new_years_day() {
    let mut world = World::new(fixture_defs(), 42);
    // 1836 is a leap year: 366 ticks reach 1 Jan 1837, and only the last one interrupts.
    for day in 1..=365 {
        assert_eq!(world.tick_day(), None, "day {day}");
    }
    assert_eq!(world.tick_day(), Some(Interrupt::NewYear));

    let snapshot = world.snapshot(TickSpeed::Pause);
    let new_year = Date::new(1837, 1, 1).expect("valid date");
    assert_eq!(snapshot.date, new_year);
    assert_eq!(snapshot.days_elapsed, 366);
    assert_eq!(
        *snapshot.log,
        [LogEntry {
            date: new_year,
            interrupt: Interrupt::NewYear
        }]
    );
}

#[test]
fn a_published_snapshot_does_not_change_when_the_world_moves_on() {
    let mut world = World::new(fixture_defs(), 42);
    let before = world.snapshot(TickSpeed::X1);
    run(&mut world, 366);
    assert_eq!(before.date, Date::CAMPAIGN_START);
    assert!(before.log.is_empty());
}

#[test]
fn commands_take_effect_on_the_next_tick_in_the_order_given() {
    let mut world = World::new(fixture_defs(), 42);
    world
        .submit(research(FRANCE, DRILL))
        .expect("drill needs nothing");
    world
        .submit(research(FRANCE, PUDDLING))
        .expect("puddling needs nothing");
    assert_eq!(world.state().countries.research[FRANCE], None);
    world.tick_day();
    assert_eq!(world.state().countries.research[FRANCE], Some(PUDDLING));
    assert_eq!(world.state().countries.research[BRITAIN], None);
}

#[test]
fn a_refused_command_leaves_no_trace() {
    let mut world = World::new(fixture_defs(), 42);
    let before = world.state_hash();
    let cases = [
        (CountryId(2), DRILL, CommandRejection::UnknownCountry),
        (BRITAIN, TechId(3), CommandRejection::UnknownTech),
        (BRITAIN, PUDDLING, CommandRejection::AlreadyKnown),
        (
            FRANCE,
            HOT_BLAST,
            CommandRejection::MissingPrerequisite(PUDDLING),
        ),
    ];
    for (country, tech, rejection) in cases {
        assert_eq!(world.submit(research(country, tech)), Err(rejection));
    }
    assert_eq!(world.state_hash(), before);
}

#[test]
fn the_same_seed_and_commands_always_reach_the_same_state() {
    let defs = fixture_defs();
    let hashes: Vec<_> = (0..20)
        .map(|seed| {
            let first = campaign(defs.clone(), seed).state_hash();
            let second = campaign(defs.clone(), seed).state_hash();
            assert_eq!(first, second, "seed {seed}");
            first
        })
        .collect();
    for (seed, hash) in hashes.iter().enumerate() {
        assert!(!hashes[..seed].contains(hash), "seed {seed} repeats a hash");
    }
}
