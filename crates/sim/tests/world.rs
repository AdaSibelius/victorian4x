//! Building a world, giving it commands, and advancing it.

#[path = "common/campaign.rs"]
mod campaign;
mod common;

use campaign::{campaign, research, DRILL, FRANCE, HOT_BLAST, PUDDLING};
use common::{fixture_defs, run, BRITAIN};
use defs::{
    BuildingId, BuildingTypeId, CountryId, Date, GoodId, Interrupt, LinkId, LinkPriority, LogEntry,
    MethodId, NodeId, PopId, TechId, TickSpeed, WorldCommand,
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

    let (wigan, paris, cape) = (NodeId(1), NodeId(2), NodeId(3));
    let (mine, ironworks) = (BuildingTypeId(0), BuildingTypeId(1));
    // The only method of the ironworks needs puddling.
    let cases = [
        (CountryId(2), wigan, mine, CommandRejection::UnknownCountry),
        (BRITAIN, NodeId(4), mine, CommandRejection::UnknownNode),
        (BRITAIN, paris, mine, CommandRejection::NotInControl),
        (BRITAIN, cape, mine, CommandRejection::NotInControl),
        (
            BRITAIN,
            wigan,
            BuildingTypeId(2),
            CommandRejection::UnknownBuildingType,
        ),
        (
            FRANCE,
            paris,
            ironworks,
            CommandRejection::MissingTech(PUDDLING),
        ),
    ];
    for (country, node, building, rejection) in cases {
        let command = WorldCommand::Build {
            country,
            node,
            building,
        };
        assert_eq!(world.submit(command), Err(rejection));
    }

    let (hand_mining, coke_smelting) = (MethodId(0), MethodId(1));
    let cases = [
        (
            BRITAIN,
            BuildingId(3),
            hand_mining,
            CommandRejection::UnknownBuilding,
        ),
        (
            FRANCE,
            BuildingId(0),
            hand_mining,
            CommandRejection::NotInControl,
        ),
        (
            BRITAIN,
            BuildingId(0),
            coke_smelting,
            CommandRejection::MethodNotOffered,
        ),
    ];
    for (country, building, method, rejection) in cases {
        let command = WorldCommand::SetMethod {
            country,
            building,
            method,
        };
        assert_eq!(world.submit(command), Err(rejection));
    }
    assert_eq!(world.state_hash(), before);
}

#[test]
fn a_refused_trade_or_link_command_leaves_no_trace() {
    let mut world = World::new(fixture_defs(), 42);
    let before = world.state_hash();
    let (coal, nobody) = (GoodId(1), CountryId(2));
    let cases = [
        (nobody, FRANCE, coal, CommandRejection::UnknownCountry),
        (BRITAIN, nobody, coal, CommandRejection::UnknownCountry),
        (BRITAIN, BRITAIN, coal, CommandRejection::TariffOnItself),
        (BRITAIN, FRANCE, GoodId(3), CommandRejection::UnknownGood),
    ];
    for (country, partner, good, rejection) in cases {
        let command = WorldCommand::SetTariff {
            country,
            partner,
            good,
            permille: 100,
        };
        assert_eq!(world.submit(command), Err(rejection));
    }

    // The road joins London and Wigan, both British.
    let (road, missing) = (LinkId(0), LinkId(u32::MAX));
    let (wigan, paris) = (NodeId(1), NodeId(2));
    let cases = [
        (BRITAIN, paris, road, CommandRejection::NotInControl),
        (BRITAIN, wigan, missing, CommandRejection::UnknownLink),
        (FRANCE, paris, road, CommandRejection::LinkElsewhere),
    ];
    for (country, node, link, rejection) in cases {
        let command = WorldCommand::UpgradeLink {
            country,
            node,
            link,
        };
        assert_eq!(world.submit(command), Err(rejection));
    }
    let cases = [
        (nobody, road, CommandRejection::UnknownCountry),
        (BRITAIN, missing, CommandRejection::UnknownLink),
        (FRANCE, road, CommandRejection::NotInControl),
    ];
    for (country, link, rejection) in cases {
        let priority = LinkPriority::Materials;
        let command = WorldCommand::SetLinkPriority {
            country,
            link,
            priority,
        };
        assert_eq!(world.submit(command), Err(rejection));
    }
    assert_eq!(world.state_hash(), before);
}

#[test]
fn a_method_stays_locked_until_its_tech_is_known() {
    let mut defs = (*fixture_defs()).clone();
    let coke_smelting = MethodId(1);
    defs.buildings[BuildingTypeId(0)]
        .methods
        .push(coke_smelting);
    let mut world = World::new(defs.into(), 42);
    let command = |country, building| WorldCommand::SetMethod {
        country,
        building,
        method: coke_smelting,
    };
    // Coke smelting needs puddling, which Britain knows and France does not.
    assert_eq!(world.submit(command(BRITAIN, BuildingId(0))), Ok(()));
    let refused = world.submit(command(FRANCE, BuildingId(2)));
    assert_eq!(refused, Err(CommandRejection::MissingTech(PUDDLING)));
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
