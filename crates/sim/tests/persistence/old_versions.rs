//! The save and command log fixtures of every shipped version. Never regenerate one: they stand
//! for files that players still have.

use defs::{
    BuildingId, BuildingTypeId, Date, GoodId, LinkId, LinkPriority, MethodId, NodeId, PopId,
    WorldCommand,
};
use sim::{CommandLog, Posting, ReplayError, Work, World};

use crate::campaign::{research, DRILL, FRANCE, HOT_BLAST, PUDDLING};
use crate::common::{run, BRITAIN};

/// `campaign(fixture_defs(), 42)`, written when each format was at version 1. Rules have changed
/// since, so today the same campaign ends in another state.
const SAVE_V1: &[u8] = include_bytes!("../fixtures/save_v1.bin");
const COMMAND_LOG_V1: &[u8] = include_bytes!("../fixtures/command_log_v1.bin");
/// `building_campaign()` of round_trip.rs, written when saves were at version 2.
const SAVE_V2: &[u8] = include_bytes!("../fixtures/save_v2.bin");
/// `trading_campaign()`, written when saves were at version 3.
const SAVE_V3: &[u8] = include_bytes!("../fixtures/save_v3.bin");

const COAL: GoodId = GoodId(1);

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
    let coal = world.explain_output(BuildingId(2), COAL, None);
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

#[test]
fn a_version_2_save_loads_with_its_economy() {
    let world = World::load(SAVE_V2).expect("version 2 saves stay readable");
    let state = world.state();
    assert_eq!((state.days_elapsed, state.seed), (100, 42));
    assert_eq!(state.commands.len(), 3);
    let queue = &state.nodes.projects[NodeId(1)];
    assert_eq!(queue.len(), 2);
    let ironworks = Work::Building {
        building_type: BuildingTypeId(1),
        method: MethodId(1),
    };
    assert_eq!(queue[0].work, ironworks);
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

#[test]
fn a_version_2_save_trades_under_the_tariffs_of_a_new_campaign() {
    let mut world = World::load(SAVE_V2).expect("version 2 saves stay readable");
    let state = world.state();
    assert!(state.shipments.is_empty());
    assert_eq!(state.countries.tariffs[BRITAIN][FRANCE][COAL], 0.1);
    // London makes no iron, so this has to come from Wigan.
    let (country, node, link) = (BRITAIN, NodeId(0), LinkId(1));
    let upgrade = WorldCommand::UpgradeLink {
        country,
        node,
        link,
    };
    assert_eq!(world.submit(upgrade), Ok(()));
    run(&mut world, 200);
    let site = &world.state().nodes.projects[node];
    let level = world.state().links.level[link];
    assert!(level == 2 || site[0].delivered[GoodId(2)] > 0.0);
    let treasury = world.state().countries.treasury[BRITAIN];
    assert!((world.explain_treasury(BRITAIN, None) - treasury).abs() < 0.01);
}

#[test]
fn a_version_3_save_loads_with_its_freight() {
    let mut world = World::load(SAVE_V3).expect("version 3 saves stay readable");
    let state = world.state();
    let (london, wigan, road) = (NodeId(0), NodeId(1), LinkId(0));
    assert_eq!((state.days_elapsed, state.seed), (20, 42));
    assert_eq!(state.countries.tariffs[FRANCE][BRITAIN][COAL], 0.25);
    assert_eq!(state.links.priority[road], LinkPriority::Materials);
    assert_eq!(state.nodes.projects[wigan][0].work, Work::Link(road));
    // Sent on days 7 and 14, 11 days away: one has arrived.
    let days: Vec<_> = state
        .shipments
        .iter()
        .map(|s| (s.departed, s.arrives))
        .collect();
    assert_eq!(days, [(7, 18), (14, 25)]);
    let arrived = state.nodes.depot[london][&(COAL, BuildingId(0))];
    assert!((arrived - state.shipments[0].amount()).abs() < 1e-9);
    // Wigan sold at 10 -> 6.25 -> 4.375, and the tariff is a quarter of that.
    let duty = state.shipments[1].duty.expect("France owns London");
    assert!((duty.pounds - 0.25 * 4.375 * state.shipments[1].amount()).abs() < 1e-6);
    let posted = state.countries.ledger[FRANCE].posted[Posting::Tariffs as usize];
    assert!((posted - duty.pounds).abs() < 1e-9);

    // The market of the next day sells what arrived.
    run(&mut world, 1);
    assert!(world.state().nodes.market[london].sold[COAL] > 0.0);
}
