//! Where fleets and armies can go, and what the way costs them.

use defs::LinkId;
use sim::CommandRejection;

use super::*;

/// A steamer at Wigan with full bunkers, good for 16 days and about 6,390 km.
fn ready_to_sail(change: impl FnOnce(&mut Defs)) -> World {
    let mut world = armed_world(change);
    submit(&mut world, order(WIGAN_IRONWORKS, STEAMER, 1));
    until_commissioned(&mut world);
    while world.explain_stores(FIRST, COAL, None) < 1.0 {
        run(&mut world, 1);
        assert!(world.state().days_elapsed < 200);
    }
    world
}

#[test]
fn a_fleet_burns_its_coal_at_full_steam_until_it_arrives() {
    let mut world = ready_to_sail(|_| ());
    let coal = |world: &World| world.state().forces.formations.stores[FIRST][COAL];
    let before = coal(&world);
    submit(&mut world, send(FIRST, CAPE));
    // 5,000 km at 399.2 km a day.
    run(&mut world, 13);
    let formations = &world.state().forces.formations;
    assert!(formations.voyage[FIRST].is_some());
    assert_eq!(formations.node[FIRST], WIGAN);
    // 12.5 units a day.
    assert_close(before - coal(&world), 13.0 * 12.5);
    let again = Err(CommandRejection::UnderWay);
    assert_eq!(world.submit(send(FIRST, WIGAN)), again);
    run(&mut world, 1);
    let formations = &world.state().forces.formations;
    assert_eq!(formations.node[FIRST], CAPE);
    assert_eq!(formations.voyage[FIRST], None);
}

#[test]
fn a_fleet_goes_no_farther_than_its_coal_lasts() {
    let mut world = ready_to_sail(|defs| {
        defs.scenario
            .links
            .last_mut()
            .expect("to the Cape")
            .distance_km = 6300.0;
        // Nobody digs coal at the Cape.
        defs.scenario.pops.retain(|pop| pop.node != CAPE);
    });
    let range = world.explain_range(FIRST, None);
    assert!((6350.0..6430.0).contains(&range), "{range}");
    submit(&mut world, send(FIRST, CAPE));
    weeks(&mut world, 6);
    assert_eq!(world.state().forces.formations.node[FIRST], CAPE);
    // The Cape has no coal for the way back.
    let stranded = Err(CommandRejection::OutOfRange);
    assert_eq!(world.submit(send(FIRST, WIGAN)), stranded);

    let mut world = ready_to_sail(|defs| {
        defs.scenario
            .links
            .last_mut()
            .expect("to the Cape")
            .distance_km = 6500.0;
    });
    assert_eq!(world.submit(send(FIRST, CAPE)), stranded);
}

#[test]
fn orders_that_lead_nowhere_are_refused() {
    let mut world = ready_to_sail(|defs| {
        // A port in London, but no sea lane from there to Wigan or the Cape.
        defs.scenario.links = defs.scenario.links.iter().skip(3).cloned().collect();
    });
    let paris = NodeId(2);
    let cases = [
        (send(FIRST, NodeId(4)), CommandRejection::UnknownNode),
        (send(FIRST, paris), CommandRejection::NotInControl),
        (
            send(FormationId(1), CAPE),
            CommandRejection::UnknownFormation,
        ),
        (send(FIRST, WIGAN), CommandRejection::AlreadyThere),
        (send(FIRST, LONDON), CommandRejection::NoWay),
    ];
    for (command, rejection) in cases {
        assert_eq!(world.submit(command), Err(rejection));
    }
}

#[test]
fn an_army_does_not_march_through_other_countries() {
    // Paris lies between Wigan and the Cape.
    let mut world = armed_world(|defs| {
        let links = &mut defs.scenario.links;
        *links = links.iter().take(2).cloned().collect();
        links[ROAD].from = NodeId(2);
        links[LinkId(1)].from = CAPE;
    });
    submit(&mut world, order(WIGAN_MINE, ARMY, 1));
    until_commissioned(&mut world);
    let refused = Err(CommandRejection::NoWay);
    assert_eq!(world.submit(send(FIRST, CAPE)), refused);
}

#[test]
fn an_army_marches_at_the_pace_of_freight_and_only_the_first_order_of_a_day_counts() {
    let mut world = armed_world(|_| ());
    submit(&mut world, order(WIGAN_MINE, ARMY, 1));
    until_commissioned(&mut world);
    submit(&mut world, send(FIRST, LONDON));
    submit(&mut world, send(FIRST, CAPE));
    // 320 km at 30 km a day: 11 days.
    run(&mut world, 11);
    assert_eq!(world.state().forces.formations.node[FIRST], WIGAN);
    run(&mut world, 1);
    let formations = &world.state().forces.formations;
    assert_eq!(formations.node[FIRST], LONDON);
    assert_eq!(formations.voyage[FIRST], None);
}
