//! What fleets and armies use up, buy, and miss.

use defs::{Cause, Posting};

use super::*;

/// An army that costs nothing, equipped at Wigan within a few days.
fn with_army(change: impl FnOnce(&mut Defs)) -> World {
    let mut world = armed_world(change);
    submit(&mut world, order(WIGAN_MINE, ARMY, 1));
    until_commissioned(&mut world);
    world
}

fn with_steamer(change: impl FnOnce(&mut Defs)) -> World {
    let mut world = armed_world(change);
    submit(&mut world, order(WIGAN_IRONWORKS, STEAMER, 1));
    until_commissioned(&mut world);
    world
}

fn readiness(world: &World) -> f64 {
    world.state().forces.formations.readiness[FIRST]
}

#[test]
fn an_army_without_any_supply_loses_a_tenth_of_its_readiness_every_day() {
    let mut world = with_army(|defs| {
        defs.scenario.buildings.remove(1);
    });
    assert_eq!(readiness(&world), 0.6);
    for day in 1..=30 {
        run(&mut world, 1);
        // Nobody in this world grows grain or, without the ironworks, makes iron.
        assert_close(readiness(&world), 0.6 * 0.9_f64.powi(day));
    }
}

#[test]
fn an_army_grows_as_ready_as_the_share_of_its_needs_that_is_met() {
    let mut world = with_army(|_| ());
    // 1,000 soldiers use 7 grain at 20 pounds and 3.5 iron at 40 a week: half of it each.
    assert_close(world.explain_upkeep(FIRST, GRAIN, None), 7.0);
    assert_close(world.explain_upkeep(FIRST, IRON, None), 3.5);
    weeks(&mut world, 30);
    assert!((readiness(&world) - 0.5).abs() < 1e-3);
    let mut terms = Vec::new();
    world.explain_readiness(FIRST, Some(&mut terms));
    let iron = terms.iter().find(|term| term.cause == Cause::Good(IRON));
    // A tenth of the way, for the half that iron makes up.
    assert_close(iron.expect("iron arrived").amount, 0.05);
    assert_eq!(world.explain_stores(FIRST, GRAIN, None), 0.0);
    // At most a week has passed since it filled up two weeks of stores.
    assert!(world.explain_stores(FIRST, IRON, None) >= 0.5 - 1e-9);
    assert_eq!(world.explain_stores(FIRST, COAL, None), 1.0);
}

#[test]
fn an_army_that_uses_the_fuel_of_ships_carries_weeks_of_it_without_bunkers() {
    let mut world = with_army(|defs| {
        defs.military.armies.supplies = vec![amount(COAL, 3.0)];
    });
    weeks(&mut world, 2);
    let stores = &world.state().forces.formations.stores[FIRST];
    // Two weeks of 3 units, less what it used since the last market.
    assert!(
        (3.0 - 1e-6..=6.0).contains(&stores[COAL]),
        "{}",
        stores[COAL]
    );
}

#[test]
fn supplies_reach_an_army_by_freight_and_cutting_the_links_starves_it() {
    // The army is in London, which makes nothing.
    let in_london = |cut: bool| {
        let mut world = armed_world(|defs| {
            defs.scenario.buildings.push(StartBuilding {
                node: LONDON,
                building: COAL_MINE,
                method: HAND_MINING,
                level: 1,
            });
            if cut {
                for mode in defs.link_modes.iter_mut() {
                    mode.capacity_per_level = 1e-9;
                }
            }
        });
        submit(&mut world, order(BuildingId(4), ARMY, 1));
        until_commissioned(&mut world);
        weeks(&mut world, 30);
        world
    };
    let (open, cut) = (in_london(false), in_london(true));
    let shipped = |world: &World| {
        let mut shipments = world.state().shipments.iter();
        shipments.any(|s| s.good == IRON && s.to == LONDON)
    };
    assert!(shipped(&open) && !shipped(&cut));
    assert!((readiness(&open) - 0.5).abs() < 1e-3);
    assert!(readiness(&cut) < 1e-3, "{}", readiness(&cut));
}

#[test]
fn a_fleet_fills_its_bunkers_at_its_port_and_the_state_pays() {
    let mut world = with_steamer(|_| ());
    assert_eq!(world.explain_range(FIRST, None), 0.0);
    // 25 tons a day are 87.5 units a week at full steam, and a tenth of that in port.
    assert_close(world.explain_upkeep(FIRST, COAL, None), 8.75);
    assert_close(world.explain_upkeep(FIRST, IRON, None), 2.0 * 1.16);
    while !world.state().days_elapsed.is_multiple_of(7) {
        run(&mut world, 1);
    }
    let state = world.state();
    let formations = &state.forces.formations;
    let (stores, market) = (&formations.stores[FIRST], &state.nodes.market[WIGAN]);
    let terms = {
        let mut terms = Vec::new();
        world.explain_posting(BRITAIN, Posting::PublicPurchases, Some(&mut terms));
        terms
    };
    let paid = stores[COAL] * market.price[COAL] + stores[IRON] * market.price[IRON];
    let fleet = terms.iter().find(|t| t.cause == Cause::Formation(FIRST));
    assert_close(fleet.expect("it bought supplies").amount, -paid);
    // 400 tons are 200 units.
    assert_close(stores[COAL], 200.0);
    let mut terms = Vec::new();
    world.explain_demand(WIGAN, COAL, Some(&mut terms));
    let forces = terms.iter().find(|t| t.cause == Cause::OrdersForForces);
    assert_close(forces.expect("the fleet ordered coal").amount, 200.0);
    weeks(&mut world, 12);
    assert!(readiness(&world) > 0.99, "{}", readiness(&world));
}

#[test]
fn forces_are_served_before_industry_when_iron_is_short() {
    // 2.2 iron a week. The army wants up to 7, and the expansion of the mine 10.
    let mut world = with_army(|defs| defs.methods[SMELTING].outputs[0].amount = 1.0);
    submit(&mut world, build(WIGAN, COAL_MINE));
    for _ in 0..3 {
        weeks(&mut world, 1);
        let state = world.state();
        assert_eq!(state.nodes.projects[WIGAN][0].delivered[IRON], 0.0);
        assert!(state.nodes.market[WIGAN].sold[IRON] > 0.0);
    }
    assert!(world.state().forces.formations.stores[FIRST][IRON] > 0.0);
}

#[test]
fn every_number_about_forces_is_the_sum_of_its_terms() {
    let mut world = with_steamer(|_| ());
    submit(&mut world, order(WIGAN_MINE, ARMY, 2));
    until_commissioned(&mut world);
    submit(&mut world, order(WIGAN_IRONWORKS, STEAMER, 2));
    for _ in 0..60 {
        run(&mut world, 1);
        let check = |value: f64, terms: Vec<defs::Term>| {
            let sum: f64 = terms.iter().map(|term| term.amount).sum();
            assert!((value - sum).abs() < 1e-9, "{value}: {terms:?}");
        };
        let mut terms = Vec::new();
        check(
            world.explain_yard_work(WIGAN_IRONWORKS, Some(&mut terms)),
            terms,
        );
        let state = world.state();
        for order in state.forces.yards.values().flatten() {
            let (mut progress, mut materials) = (Vec::new(), Vec::new());
            check(
                world.explain_progress(order.id, Some(&mut progress)),
                progress,
            );
            check(
                world.explain_materials(order.id, Some(&mut materials)),
                materials,
            );
        }
        for id in state.forces.formations.node.ids() {
            let mut terms = Vec::new();
            let ready = world.explain_readiness(id, Some(&mut terms));
            assert_eq!(ready, state.forces.formations.readiness[id]);
            assert!((0.0..=1.0).contains(&ready), "{ready}");
            check(ready, terms);
            let mut terms = Vec::new();
            check(world.explain_range(id, Some(&mut terms)), terms);
            for good in [GRAIN, COAL, IRON] {
                let (mut upkeep, mut stores) = (Vec::new(), Vec::new());
                check(world.explain_upkeep(id, good, Some(&mut upkeep)), upkeep);
                check(world.explain_stores(id, good, Some(&mut stores)), stores);
            }
        }
    }
}
