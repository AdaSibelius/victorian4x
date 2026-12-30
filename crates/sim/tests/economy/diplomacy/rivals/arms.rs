//! What rivals put under arms.

use defs::StartForce;

use super::*;

#[test]
fn a_rival_orders_one_army_at_a_time_until_it_has_enough() {
    let mut world = awake(|defs| {
        defs.ai.industry.reserve_weeks = 0.0;
        // France has 135,000 people in Paris and Wigan: four armies of 1,000 soldiers.
        defs.ai.armament.soldiers_per_thousand = 30.0;
        defs.ai.armament.ships_per_thousand = 0.0;
        defs.ai.armament.artillery = 0;
    });
    let armies = |world: &World| {
        let formations = &world.state().forces.formations;
        let ours = formations.country.ids();
        let ours = ours.filter(|id| formations.country[*id] == FRANCE);
        ours.map(|id| formations.count[id]).collect::<Vec<u16>>()
    };
    let mut seen = Vec::new();
    for _ in 0..12 {
        run(&mut world, 30);
        for orders in world.state().forces.yards.values() {
            assert!(orders.iter().all(|order| order.count == 1), "{orders:?}");
        }
        seen.push(armies(&world).len());
    }
    assert!(
        seen.windows(2).all(|pair| pair[1] <= pair[0] + 1),
        "{seen:?}"
    );
    assert_eq!(armies(&world), [1, 1, 1, 1], "{seen:?}");
}

#[test]
fn a_country_that_starts_with_an_army_has_it_ready_and_supplied_on_the_first_day() {
    let world = theater(|defs| {
        defs.military.supply.stores_weeks = 4.0;
        defs.military.armies.supplies.push(defs::Amount {
            good: GRAIN,
            amount: 7.0,
        });
        defs.scenario.forces = vec![StartForce {
            node: PARIS,
            parts: army(),
            count: 2,
        }];
    });
    let formations = &world.state().forces.formations;
    let army = formations.country.ids().next().expect("it was there first");
    assert_eq!(formations.country[army], FRANCE);
    assert_eq!((formations.node[army], formations.count[army]), (PARIS, 2));
    // 2,000 soldiers eat 2 a day. They began with four weeks' worth, and nobody sells grain in Paris.
    assert_close(formations.stores[army][GRAIN], 4.0 * 14.0 - 7.0 * 2.0);
    assert_close(world.explain_readiness(army, None), 1.0);
}

#[test]
fn a_great_power_builds_ships_until_it_has_three_fifths_of_its_rivals_fleet() {
    let mut world = awake(|defs| {
        defs.diplomacy.crises.great_powers = 3;
        defs.ai.industry.reserve_weeks = 0.0;
        // For no other reason.
        defs.ai.armament.soldiers_per_thousand = 0.0;
        defs.ai.armament.ships_per_thousand = 0.0;
        defs.scenario.forces = vec![StartForce {
            node: LONDON,
            parts: ship(),
            count: 20,
        }];
    });
    let fleets = |world: &World, country| world.explain_national_power(country, None);
    let formations = |world: &World| world.state().forces.formations.node.len();
    for _ in 0..24 {
        let built = formations(&world);
        run(&mut world, 31);
        if formations(&world) == built && built > 1 {
            break;
        }
    }
    let wanted = 0.6 * fleets(&world, BRITAIN);
    let ship = fleets(&world, FRANCE) / (formations(&world) - 1) as f64;
    let missing = wanted - fleets(&world, FRANCE);
    assert!(missing < ship, "{missing} with ships of {ship}");
    assert!(missing > -ship, "{missing} with ships of {ship}");
}
