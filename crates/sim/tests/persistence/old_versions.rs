//! The save and command log fixtures of every shipped version. Never regenerate one: they stand
//! for files that players still have.

use defs::{
    BuildingId, BuildingTypeId, Cause, Date, GoodId, IgId, LawId, LinkId, LinkPriority, MethodId,
    NodeId, PopId, Posting, ProjectId, Rate, TechBranch, Work, WorldCommand,
};
use sim::{CommandLog, ReplayError, World};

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
/// `governed_campaign()`, written when saves were at version 4.
const SAVE_V4: &[u8] = include_bytes!("../fixtures/save_v4.bin");

/// `reforming_campaign()`, written when saves were at version 5.
const SAVE_V5: &[u8] = include_bytes!("../fixtures/save_v5.bin");

const COAL: GoodId = GoodId(1);

#[test]
fn a_version_1_save_loads_with_its_progress() {
    let world = World::load(SAVE_V1).expect("version 1 saves stay readable");
    let state = world.state();
    // 400 days after 1 Jan 1836, a leap year: 34 days into 1837.
    assert_eq!(state.date, Date::new(1837, 2, 4).expect("valid date"));
    assert_eq!((state.days_elapsed, state.seed), (400, 42));
    assert_eq!(*state.countries.treasury, [1_000_000.0, -50_000.0]);
    let industry = |country| state.countries.research[country].active_in(TechBranch::Industry);
    assert_eq!(industry(BRITAIN), Some(HOT_BLAST));
    assert_eq!(industry(FRANCE), Some(PUDDLING));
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
    // 3 grain and 0.5 coal per 1,000 people when 12% of them work (the built-in economy), one and a
    // quarter times over at 90% of base prices (the built-in budget, ADR-088).
    let wage = (3.0 * 20.0 + 0.5 * 10.0) / 1000.0 / 0.12 * 0.9 * 1.25;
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

#[test]
fn a_version_3_save_explains_its_numbers_and_what_it_never_wrote_down() {
    let mut world = World::load(SAVE_V3).expect("version 3 saves stay readable");
    let wigan = NodeId(1);
    let mut terms = Vec::new();
    let supply = world.explain_supply(wigan, COAL, Some(&mut terms));
    assert!(supply > 0.0);
    assert!((supply - world.state().nodes.market[wigan].supply[COAL]).abs() < 0.01);
    assert_eq!(terms.len(), 1);
    assert_eq!(terms[0].cause, Cause::Unrecorded);
    for pop in world.state().pops.node.ids() {
        let (size, wealth) = (world.state().pops.size[pop], world.state().pops.wealth[pop]);
        assert!((world.explain_pop_size(pop, None) - size).abs() < 0.01);
        assert!((world.explain_wealth(pop, None) - wealth).abs() < 0.01);
    }
    // The rate of the fixture's economy.ron, which version 3 charged everywhere.
    assert_eq!(world.explain_rate(BRITAIN, Rate::IncomeTax, None), 0.1);
    // Its link upgrade can be cancelled like any other project.
    let (country, project) = (BRITAIN, ProjectId(0));
    let cancel = WorldCommand::CancelProject { country, project };
    assert_eq!(world.submit(cancel), Ok(()));

    // The next market writes everything down.
    run(&mut world, 1);
    assert!(world.state().nodes.projects[wigan].is_empty());
    terms.clear();
    world.explain_supply(wigan, COAL, Some(&mut terms));
    assert!(terms.iter().all(|term| term.cause != Cause::Unrecorded));
}

#[test]
fn a_version_4_save_loads_with_its_taxes_queue_and_ledgers() {
    let world = World::load(SAVE_V4).expect("version 4 saves stay readable");
    let state = world.state();
    let wigan = NodeId(1);
    assert_eq!((state.days_elapsed, state.seed), (30, 42));
    let tax = |country| state.countries.rates[country].income_tax;
    assert_eq!([BRITAIN, FRANCE].map(tax), [0.25, 0.1]);
    let mine = Work::Building {
        building_type: BuildingTypeId(0),
        method: MethodId(0),
    };
    let queue: Vec<_> = state.nodes.projects[wigan]
        .iter()
        .map(|project| (project.id, project.work))
        .collect();
    assert_eq!(
        queue,
        [(ProjectId(2), mine), (ProjectId(0), Work::Link(LinkId(0)))]
    );
    // The mine of Wigan is the only one with coal to offer there.
    let mut terms = Vec::new();
    world.explain_supply(wigan, COAL, Some(&mut terms));
    assert_eq!(terms.len(), 1);
    assert_eq!(terms[0].cause, Cause::Building(BuildingId(0)));
    // British pops paid a quarter of last week's income.
    let savings = &state.pops.savings[PopId(1)];
    assert!(savings.wages > 0.0);
    let income = savings.wages + savings.dividends + savings.freight;
    assert!((savings.tax + 0.25 * income).abs() < 1e-6);
}

#[test]
fn a_version_4_save_gains_a_government() {
    let mut world = World::load(SAVE_V4).expect("version 4 saves stay readable");
    let governance = world.defs().governance.clone();
    let countries = &world.state().countries;
    for country in countries.laws.ids() {
        assert_eq!(countries.laws[country], governance.starting_laws);
        // All of its people are laborers or clerks, and only laborers have a group.
        assert!((world.explain_clout(country, IgId(0), None) - 1.0).abs() < 1e-9);
    }
    assert_eq!(world.state().nodes.colony[NodeId(3)], None);
    // The clerks of London are France's here, and study from now on. Britain has chosen nothing for
    // them, but France makes up its own mind on the first of the month.
    run(&mut world, 7);
    let research = &world.state().countries.research[FRANCE];
    let earned: f64 = research
        .spare
        .iter()
        .chain(research.progress.values())
        .sum();
    assert!(earned > 0.0 && research.active != [None; 3], "{research:?}");
}

#[test]
fn a_version_5_save_loads_with_its_laws_research_and_colony() {
    let mut world = World::load(SAVE_V5).expect("version 5 saves stay readable");
    let state = world.state();
    let (closed_ports, cape) = (LawId(1), NodeId(3));
    assert_eq!((state.days_elapsed, state.seed), (45, 42));
    assert_eq!(state.countries.laws[BRITAIN].trade, closed_ports);
    // The least that law allows.
    assert_eq!(state.countries.tariffs[BRITAIN][FRANCE][COAL], 0.5);
    let mut terms = Vec::new();
    world.explain_approval(BRITAIN, IgId(0), Some(&mut terms));
    let law = terms.iter().find(|t| t.cause == Cause::Law(closed_ports));
    assert_eq!(law.map(|term| term.amount), Some(-4.0));

    // 60% of six weeks' points went to the drill, 20% to hot blast, and 20% found no use.
    let research = &state.countries.research[BRITAIN];
    let (drill, hot_blast) = (research.progress[&DRILL], research.progress[&HOT_BLAST]);
    assert!(drill > 6.0 * 0.6 * 4.0, "{drill}");
    assert!((drill - 3.0 * hot_blast).abs() < 1e-9);
    let society = research.spare[TechBranch::Society as usize];
    assert!((society - hot_blast).abs() < 1e-9);

    // One monthly count brought a tenth of the colony, and its next supplies are there.
    let colony = state.nodes.colony[cape].as_ref().expect("work goes on");
    assert_eq!(colony.country, BRITAIN);
    assert_eq!(colony.delivered[COAL], 4.0);
    assert!((world.explain_colony_progress(cape, None) - 0.1).abs() < 1e-9);
    // Under the rules of today, Britain learns to drill on 29 July, which speeds colonies up. So the
    // last count is on 1 October, 274 days after the start, and not on 1 November.
    run(&mut world, 228);
    assert_eq!(world.state().nodes.owner[cape], None);
    run(&mut world, 1);
    assert_eq!(world.state().nodes.owner[cape], Some(BRITAIN));
}
