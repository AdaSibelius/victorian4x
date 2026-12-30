//! Goods move between markets when that pays, as far as there is room, and stay their maker's.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use defs::{Defs, LinkId, NodeId};
use sim::World;

use crate::common::run;
use crate::setup::*;

#[test]
fn goods_move_only_when_the_spread_exceeds_the_freight() {
    // The spread is 7.5, see `coal_for_london`.
    for (freight, moves) in [(7.6, false), (7.4, true)] {
        let mut world = coal_for_london(freight, |_| {});
        weeks(&mut world, 1);
        let prices = [LONDON, WIGAN].map(|node| world.state().nodes.market[node].price[COAL]);
        assert_eq!(prices, [13.75, 6.25]);
        assert_eq!(world.state().in_transit().count() > 0, moves, "{freight}");
    }
}

#[test]
fn a_shipment_travels_for_days_and_is_paid_for_when_it_is_sold() {
    let mut world = coal_for_london(6.4, |_| {});
    let before = world.state().buildings.cash[WIGAN_MINE];
    weeks(&mut world, 1);
    let shipment = world.state().shipments[0].clone();
    // Landed at 12.65, coal finds buyers at that price as long as London is short by
    // (12.65 / 10 - 1) / 0.75 of its 40.
    let sent = 40.0 * (1.0 - 0.265 / 0.75);
    assert_close(shipment.amount(), sent);
    assert_close(shipment.freight, sent * 6.4);
    // 320 km at 30 km a day.
    assert_eq!((shipment.departed, shipment.arrives), (7, 18));
    let wages = 2000.0 * world.state().pops.previous_wage[WIGAN_LABORERS];
    let cash = world.state().buildings.cash[WIGAN_MINE];
    assert_close(cash, before - wages - sent * 6.4);
    assert_close(world.explain_net_flow(WIGAN, COAL, None), -sent);

    run(&mut world, 10);
    assert!(world.state().nodes.depot[LONDON].is_empty());
    run(&mut world, 1);
    let depot = &world.state().nodes.depot[LONDON];
    assert_close(depot[&(COAL, WIGAN_MINE)], sent);
    assert_close(world.explain_net_flow(LONDON, COAL, None), sent);

    // The market of day 21 sells all of it. The mine receives the price, and nobody at Wigan
    // buys anything.
    run(&mut world, 2);
    let before = world.clone();
    run(&mut world, 1);
    let (state, market) = (world.state(), &world.state().nodes.market[LONDON]);
    assert_close(market.sold[COAL], sent);
    assert_eq!(state.nodes.market[WIGAN].sold[COAL], 0.0);
    let run = state.buildings.last_run[WIGAN_MINE].expect("it runs");
    let wages = 2000.0 * run.staffing * state.pops.wage[WIGAN_LABORERS];
    let freight: f64 = departing(&world).map(|shipment| shipment.freight).sum();
    let earned = state.buildings.cash[WIGAN_MINE] - before.state().buildings.cash[WIGAN_MINE];
    assert_close(earned, sent * market.price[COAL] - wages - freight);
}

#[test]
fn freight_is_earned_by_the_people_at_both_ends_of_the_link() {
    let mut world = coal_for_london(6.4, |_| {});
    let before = world.state().pops.wealth.clone();
    weeks(&mut world, 1);
    let state = world.state();
    let freight = state.shipments[0].freight;
    // 40,000 clerks in London and 25,000 laborers at Wigan, after 10% tax.
    let gained = |pop| state.pops.wealth[pop] - before[pop];
    let wages = 2000.0 * state.pops.wage[WIGAN_LABORERS];
    assert_close(gained(defs::PopId(0)), 0.9 * freight * 40.0 / 65.0);
    assert_close(
        gained(WIGAN_LABORERS),
        0.9 * (freight * 25.0 / 65.0 + wages),
    );
}

#[test]
fn ships_need_a_berth_at_both_ends() {
    // Paris wants coal and London has a mine; the fixture's berths belong to coal mines.
    let by_sea = |mine_in_paris: bool| {
        let mut world = world(|defs| {
            defs.scenario.buildings[0].node = LONDON;
            defs.scenario.pops[1].node = LONDON;
            defs.scenario
                .buildings
                .truncate(1 + 2 * usize::from(mine_in_paris));
            // Paris has a mine but digs nothing.
            defs.scenario.pops[2].profession = CLERKS;
            defs.professions[CLERKS].basic_needs = vec![amount(COAL, 1.0)];
        });
        weeks(&mut world, 1);
        let sent = departing(&world).map(|shipment| shipment.amount()).sum();
        sent
    };
    assert_eq!(by_sea(false), 0.0);
    // 500 tons a week at one level of 2-ton coal, and Paris would take 90 units.
    let sent: f64 = by_sea(true);
    assert!(sent > 0.0 && sent <= 90.0 * 2.0, "{sent}");
}

/// What left on the last day.
fn departing(world: &World) -> impl Iterator<Item = &sim::Shipment> {
    let state = world.state();
    let today = move |shipment: &&sim::Shipment| shipment.departed == state.days_elapsed;
    state.shipments.iter().filter(today)
}

/// Tons in the busiest seven days in a row.
fn busiest_week(by_day: &BTreeMap<u64, f64>) -> f64 {
    let week = |first: &u64| {
        by_day
            .range(first..&(first + 7))
            .map(|(_, tons)| tons)
            .sum()
    };
    by_day.keys().map(week).fold(0.0, f64::max)
}

#[test]
fn every_shipment_pays_and_no_link_or_port_exceeds_its_capacity() {
    // A tenth of the real capacity, so that links and ports fill up.
    let mut defs: Defs = scenario_defs();
    for mode in &mut *defs.link_modes {
        mode.capacity_per_level /= 10.0;
    }
    defs.economy.freight.berths[0].tons_per_level /= 10.0;
    // No link falls into disrepair, so the capacity stays the same all the time.
    for mode in &mut defs.companies.carriers.modes {
        mode.supplies.clear();
    }
    let port = defs.economy.freight.berths[0].building;
    let defs = Arc::new(defs);
    let mut full_links = 0;
    for seed in 0..20 {
        let mut world = World::new(defs.clone(), seed);
        let mut links: BTreeMap<LinkId, BTreeMap<u64, f64>> = BTreeMap::new();
        let mut ports: BTreeMap<NodeId, BTreeMap<u64, f64>> = BTreeMap::new();
        for _ in 0..18 {
            weeks(&mut world, 1);
            for shipment in departing(&world) {
                let price = |node| world.state().nodes.market[node].price[shipment.good];
                let duty = shipment.duty.map_or(0.0, |duty| duty.pounds);
                let charge = (shipment.freight + duty) / shipment.amount();
                let spread = price(shipment.to) - price(shipment.from);
                assert!(spread > charge, "seed {seed}: {spread} for {charge}");

                let tons = shipment.amount() * defs.goods[shipment.good].tons_per_unit;
                let mut at = shipment.from;
                let mut visited = BTreeSet::new();
                for leg in &shipment.legs {
                    let link = &defs.scenario.links[leg.link];
                    let next = if link.from == at { link.to } else { link.from };
                    *links
                        .entry(leg.link)
                        .or_default()
                        .entry(leg.enters)
                        .or_default() += tons;
                    if defs.link_modes[link.mode].sea {
                        let lands = leg.enters + u64::from(world.transit_days(leg.link));
                        for (node, day) in [(at, leg.enters), (next, lands)] {
                            *ports.entry(node).or_default().entry(day).or_default() += tons;
                        }
                    }
                    assert!(visited.insert(at), "seed {seed}: it goes in circles");
                    at = next;
                }
                assert_eq!(at, shipment.to);
                assert!(!visited.is_empty());
            }
        }
        for (link, by_day) in &links {
            let (tons, capacity) = (
                busiest_week(by_day),
                world.explain_link_capacity(*link, None),
            );
            assert!(tons <= capacity + 1e-6, "seed {seed}: {tons} of {capacity}");
            full_links += u32::from(tons > 0.999 * capacity);
        }
        for (node, by_day) in &ports {
            let port = defs
                .scenario
                .buildings
                .iter()
                .find(|b| (b.node, b.building) == (*node, port));
            let capacity = 80.0 * f64::from(port.expect("ships call at ports only").level);
            let tons = busiest_week(by_day);
            assert!(tons <= capacity + 1e-6, "seed {seed}: {tons} of {capacity}");
        }
    }
    assert!(full_links > 20, "only {full_links} links were ever full");
}
