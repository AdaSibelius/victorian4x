//! What the UI reads, compared with the world it was read from.

use std::path::Path;
use std::sync::Arc;

use defs::{
    load_defs, Cause, CountryId, Defs, Figure, Measure, NodeId, Pact, Posting, Snapshot, TickSpeed,
    WorldCommand,
};
use runner::Projector;
use sim::World;

const BRITAIN: CountryId = CountryId(0);

fn scenario() -> Arc<Defs> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/north_atlantic");
    Arc::new(load_defs(&dir).expect("data/ is valid"))
}

/// The real scenario with construction, a link upgrade, and a method switch under way.
fn busy_world() -> World {
    let defs = scenario();
    let mut world = World::new(defs.clone(), 42);
    let country = BRITAIN;
    for (building, site) in (0..).map(defs::BuildingId).zip(&defs.scenario.buildings) {
        let _refused_abroad = world.submit(WorldCommand::Build {
            country,
            node: site.node,
            building: site.building,
        });
        for method in &defs.buildings[site.building].methods {
            let _refused_without_tech = world.submit(WorldCommand::SetMethod {
                country,
                building,
                method: *method,
            });
        }
    }
    let link = defs::LinkId(0);
    let node = defs.scenario.links[link].from;
    let upgrade = WorldCommand::UpgradeLink {
        country,
        node,
        link,
    };
    assert_eq!(world.submit(upgrade), Ok(()));
    world
}

fn run(world: &mut World, projector: &mut Projector, days: u32) -> Snapshot {
    for _ in 0..days {
        world.tick_day();
        projector.day_passed(world);
    }
    projector.snapshot(world, TickSpeed::Pause, None)
}

/// The number as the world stores it. `None` where it stores only what the number follows from;
/// `crates/sim` tests those derivations.
fn stored(world: &World, measure: Measure) -> Option<f64> {
    let state = world.state();
    let market = |node: NodeId| &state.nodes.market[node];
    let value = match measure {
        Measure::Price(node, good) => market(node).price[good],
        Measure::Supply(node, good) => market(node).supply[good],
        Measure::Demand(node, good) => market(node).demand[good],
        Measure::BuildingLevel(building) => state.buildings.level[building].into(),
        Measure::LinkLevel(link) => state.links.level[link].into(),
        Measure::TransitDays(link) => world.transit_days(link).into(),
        Measure::PopSize(pop) => state.pops.size[pop],
        Measure::Wealth(pop) => state.pops.wealth[pop],
        Measure::Wage(pop) => state.pops.wage[pop],
        Measure::Treasury(country) => state.countries.treasury[country],
        Measure::WeekPosted(country, posting) => {
            state.countries.ledger[country].posted[posting as usize]
        }
        Measure::Rate(country, rate) => state.countries.rates[country][rate],
        Measure::Debt(country) => {
            let loans = state.countries.debt[country].loans.values();
            loans.map(|loan| loan.owed).sum()
        }
        Measure::Bonds { country, lender } => state.countries.debt[country].loans[&lender].owed,
        Measure::Notes(country) => {
            let bank = &state.countries.bank[country];
            bank.notes_before + bank.notes_issued
        }
        Measure::TariffRate {
            importer,
            partner,
            good,
        } => {
            // A trade pact cuts what they have set.
            let pact = state.diplomacy.pact(importer, partner, Pact::Trade);
            return pact
                .is_none()
                .then(|| state.countries.tariffs[importer][partner][good]);
        }
        _ => return None,
    };
    Some(value)
}

#[test]
fn every_displayed_number_is_the_sum_of_its_terms_and_true_to_the_world() {
    let (mut world, mut projector) = (busy_world(), Projector::default());
    let mut compared = 0;
    // The first day, market days, days between them, a month's turn, and later years.
    for days in [0, 1, 6, 3, 21, 1, 334, 5, 400] {
        let snapshot = run(&mut world, &mut projector, days);
        for (measure, figure) in snapshot.figures.iter() {
            let value = figure.value;
            assert!(value.is_finite(), "{measure:?}: {value}");
            let sum: f64 = figure.terms.iter().map(|term| term.amount).sum();
            assert!((sum - value).abs() < 0.01, "{measure:?}: {figure:?}");
            if let Some(stored) = stored(&world, measure) {
                assert!((stored - value).abs() < 0.01, "{measure:?}: {stored}");
                compared += 1;
            }
        }
    }
    assert!(compared > 1000);
}

#[test]
fn the_year_adds_up_its_weeks_including_costs_between_two_settlements() {
    let (mut world, mut projector) = (busy_world(), Projector::default());
    fn year(snapshot: &Snapshot, posting: Posting) -> Figure<'_> {
        snapshot
            .figures
            .get(Measure::YearPosted(BRITAIN, posting))
            .unwrap()
    }
    // Everything posted since the start, from the treasury alone: no settlement can hide any.
    let start = world.state().countries.treasury[BRITAIN];
    for days in [0, 5, 1, 1, 90, 200] {
        let snapshot = run(&mut world, &mut projector, days);
        let net = snapshot.figures.get(Measure::YearNet(BRITAIN)).unwrap();
        let change = world.state().countries.treasury[BRITAIN] - start;
        assert!((net.value - change).abs() < 0.01, "{}: {change}", net.value);
    }
    let snapshot = projector.snapshot(&world, TickSpeed::Pause, None);
    let capital = year(&snapshot, Posting::StartupCapital);
    assert!(capital.value < 0.0, "no level was ever finished");
    // 297 days are 43 weeks: three quarters and four weeks.
    assert_eq!(capital.terms.len(), 4);
    let latest = capital.terms.last().expect("four quarters");
    assert_eq!(latest.cause, Cause::QuarterTo(world.state().date));

    // After two years, only the last 52 weeks count. Three days on, the current one is complete.
    run(&mut world, &mut projector, 3);
    let mut weeks = Vec::new();
    for _ in 0..104 {
        run(&mut world, &mut projector, 7);
        weeks.push(world.state().countries.ledger[BRITAIN].posted[Posting::IncomeTax as usize]);
    }
    let snapshot = projector.snapshot(&world, TickSpeed::Pause, None);
    let expected: f64 = weeks[52..].iter().sum();
    let tax = year(&snapshot, Posting::IncomeTax).value;
    assert!((tax - expected).abs() < 0.01, "{tax}, not {expected}");
}

#[test]
fn history_changes_once_a_week_and_keeps_what_each_week_ended_with() {
    let (mut world, mut projector) = (busy_world(), Projector::default());
    let measure = Measure::Treasury(BRITAIN);
    let mut expected = Vec::new();
    let mut before = run(&mut world, &mut projector, 0).history;
    for day in 1..=70 {
        let history = run(&mut world, &mut projector, 1).history;
        // Weeks begin on market days: 7, 14, and so on.
        let week_over = day % 7 == 6;
        assert_eq!(Arc::ptr_eq(&history, &before), !week_over, "day {day}");
        if week_over {
            expected.push(world.state().countries.treasury[BRITAIN]);
        }
        before = history;
    }
    assert_eq!(before.weeks().count(), expected.len());
    for (week, expected) in before.weeks().zip(expected) {
        let value = week.value(measure).expect("Britain has a treasury");
        assert!((value - expected).abs() < 0.01, "{:?}: {value}", week.ends);
    }
}

/// A full-size world has a million of them, which take long to work out twice (ADR-054).
#[test]
fn the_last_day_of_a_week_shares_its_figures_with_the_history_and_no_other_day_does() {
    let (mut world, mut projector) = (busy_world(), Projector::default());
    run(&mut world, &mut projector, 0);
    for day in 1..=15 {
        let first = run(&mut world, &mut projector, 1);
        let again = projector.snapshot(&world, TickSpeed::Pause, None);
        let is_shared = Arc::ptr_eq(&first.figures, &again.figures);
        assert_eq!(is_shared, day % 7 == 6, "day {day}");
        // Whoever has seen no day before works them out from the world alone.
        let treasury = Measure::Treasury(BRITAIN);
        let anew = Projector::default().snapshot(&world, TickSpeed::Pause, None);
        let [shared, anew] = [&again, &anew].map(|it| it.figures.get(treasury).unwrap());
        assert_eq!(shared, anew, "day {day}");
    }
}

#[test]
fn a_published_snapshot_does_not_change_when_the_world_moves_on() {
    let mut world = World::new(scenario(), 42);
    let mut projector = Projector::default();
    let published = projector.snapshot(&world, TickSpeed::Pause, None);
    // Past New Year, which adds to the shared log, and many weeks of history.
    let later = run(&mut world, &mut projector, 366);
    let new_year = defs::Interrupt::NewYear;
    assert!(later.log.iter().any(|entry| entry.interrupt == new_year));
    assert_eq!(later.history.weeks().count(), 52);
    assert_eq!(published.date, scenario().scenario.start);
    assert!(published.log.is_empty());
    assert_eq!(published.history.weeks().count(), 0);
}

#[test]
fn node_sol_price_index_and_national_freight_load_match_their_weighted_definitions() {
    let (mut world, mut projector) = (busy_world(), Projector::default());
    let snapshot = run(&mut world, &mut projector, 35);

    // NodeStandardOfLiving equals population-weighted average of local pop SoLs.
    let london = NodeId(0);
    let mut pop_total = 0.0;
    let mut sol_weighted = 0.0;
    for pop in snapshot.pops.ids() {
        if snapshot.pops[pop].node == london {
            let size = snapshot.figures.value(Measure::PopSize(pop)).unwrap();
            let sol = snapshot
                .figures
                .value(Measure::StandardOfLiving(pop))
                .unwrap();
            pop_total += size;
            sol_weighted += size * sol;
        }
    }
    let expected_node_sol = sol_weighted / pop_total;
    let node_fig = snapshot
        .figures
        .get(Measure::NodeStandardOfLiving(london))
        .unwrap();
    assert!(
        (node_fig.value - expected_node_sol).abs() < 0.01,
        "{} != {expected_node_sol}",
        node_fig.value
    );

    // PriceIndex equals mean PriceOverNormal across Britain's domestic markets.
    let mut market_sum = 0.0;
    let mut market_count = 0.0;
    for row in &snapshot.markets {
        if snapshot.owners[row.node] == Some(BRITAIN) {
            market_sum += snapshot
                .figures
                .value(Measure::PriceOverNormal(row.node, row.good))
                .unwrap();
            market_count += 1.0;
        }
    }
    let expected_price_idx = market_sum / market_count;
    let price_fig = snapshot.figures.get(Measure::PriceIndex(BRITAIN)).unwrap();
    assert!(
        (price_fig.value - expected_price_idx).abs() < 0.01,
        "{} != {expected_price_idx}",
        price_fig.value
    );

    // NationalFreightLoad equals capacity-weighted LinkLoad across links touching Britain.
    let defs = world.defs();
    let mut cap_total = 0.0;
    let mut load_weighted = 0.0;
    for link in snapshot.links.ids() {
        let def = &defs.scenario.links[link];
        if snapshot.owners[def.from] == Some(BRITAIN) || snapshot.owners[def.to] == Some(BRITAIN) {
            let cap = snapshot.figures.value(Measure::LinkCapacity(link)).unwrap();
            let load = snapshot.figures.value(Measure::LinkLoad(link)).unwrap();
            cap_total += cap;
            load_weighted += cap * load;
        }
    }
    let expected_freight = load_weighted / cap_total;
    let freight_fig = snapshot
        .figures
        .get(Measure::NationalFreightLoad(BRITAIN))
        .unwrap();
    assert!(
        (freight_fig.value - expected_freight).abs() < 0.01,
        "{} != {expected_freight}",
        freight_fig.value
    );
}
