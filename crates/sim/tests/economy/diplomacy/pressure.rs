//! What makes countries give in without a war, tired of one, and wary of each other: gunboats,
//! exhaustion, ships on order, and frontiers that two of them divide.

use defs::{Cause, Concert, Interrupt, StartForce, Term};
use sim::CommandRejection;

use super::peace::wigan_occupied;
use super::*;

fn amount(terms: &[Term], cause: Concert) -> f64 {
    let term = terms
        .iter()
        .find(|term| term.cause == Cause::Concert(cause));
    term.map_or(0.0, |term| term.amount)
}

#[test]
fn a_long_war_with_losses_and_no_trade_tires_a_side_and_stirs_up_its_people() {
    let mut world = wigan_occupied(|_| {});
    // The fleets meet in the Channel, and the larger one closes it.
    for (country, ships) in [(FRANCE, 2), (BRITAIN, 10)] {
        let fleet = raise(&mut world, country, SHIP, ships);
        let patrol = Mission::SeaLane(CHANNEL);
        order(&mut world, assign(country, fleet, patrol));
    }
    run(&mut world, 30);

    let conflict = &world.state().diplomacy.wars[WAR];
    let WarPhase::Fought { since } = conflict.phase else {
        panic!("the war goes on");
    };
    let months = (world.state().days_elapsed - since) as f64 / 30.0;
    for (side, country) in [BRITAIN, FRANCE].into_iter().enumerate() {
        let ours = &conflict.sides[side];
        let tired = months + 40.0 * ours.losses + 0.05 * ours.trade_stopped;
        assert_explained(tired, |out| world.explain_exhaustion(WAR, side, out));
        let mut terms = Vec::new();
        world.explain_unrest(country, Some(&mut terms));
        assert_close(amount(&terms, Concert::Exhaustion), 0.005 * tired);
    }
    let [britain, france] = [0, 1].map(|side| world.explain_exhaustion(WAR, side, None));
    assert!(conflict.sides[1].trade_stopped > 0.0);
    assert!(conflict.sides[1].losses > 0.0);
    assert!(france > britain && britain > months - 1e-9);
}

#[test]
fn a_fleet_off_the_coast_makes_a_country_readier_to_give_in() {
    // Ten ships of 20 guns close the 450 km many times over, and one of them does not.
    let mut world = theater(|defs| defs.diplomacy.seas.power_per_1000_km = 1e4);
    let asked = demands(&[Demand::Reparations]);
    let submission = |world: &World| {
        let mut terms = Vec::new();
        let total = world.explain_submission(BRITAIN, FRANCE, &asked, Some(&mut terms));
        assert_explained(total, |out| {
            world.explain_submission(BRITAIN, FRANCE, &asked, out)
        });
        (total, amount(&terms, Concert::Gunboats))
    };
    let fleet = raise(&mut world, BRITAIN, SHIP, 1);
    let (before, none) = submission(&world);
    assert_eq!(none, 0.0);
    let patrol = Mission::SeaLane(CHANNEL);
    order(&mut world, assign(BRITAIN, fleet, patrol));
    let share = world.explain_power(fleet, None) / (0.45 * 1e4);
    assert!(share > 0.0 && share < 1.0, "{share}");
    let (after, gunboats) = submission(&world);
    assert_close(gunboats, 15.0 * share);
    assert_close(after - before, gunboats);
    // It is off the coast of France, not of Prussia.
    let mut terms = Vec::new();
    world.explain_submission(BRITAIN, PRUSSIA, &asked, Some(&mut terms));
    assert_eq!(amount(&terms, Concert::Gunboats), 0.0);
}

#[test]
fn two_great_powers_that_both_build_ships_like_each_other_less() {
    let mut world = theater(|defs| {
        defs.diplomacy.crises.great_powers = 2;
        // Nothing on order is ever finished.
        for yard in &mut defs.military.yards {
            yard.work_per_level = 1e-6;
        }
        defs.scenario.forces = [LONDON, PARIS]
            .map(|node| StartForce {
                node,
                parts: ship(),
                count: 5,
            })
            .to_vec();
    });
    let race = |world: &World| {
        let mut terms = Vec::new();
        world.explain_relations(BRITAIN, FRANCE, Some(&mut terms));
        amount(&terms, Concert::NavalRace)
    };
    let build = |world: &mut World, country: CountryId, node: NodeId| {
        let building = building_of(world, node, IRONWORKS);
        let designs = &world.state().forces.designs;
        let mut ids = designs.country.ids();
        let design = ids.find(|id| designs.country[*id] == country && designs.parts[*id] == ship());
        let units = WorldCommand::OrderUnits {
            country,
            building,
            design: design.expect("both saved it"),
            count: 1,
        };
        order(world, units);
        run(world, 31);
    };
    build(&mut world, BRITAIN, LONDON);
    assert_eq!(race(&world), 0.0, "one alone races with nobody");
    build(&mut world, FRANCE, PARIS);
    assert_eq!(race(&world), -10.0);
    // Allies build side by side.
    sign(&mut world, BRITAIN, FRANCE, Pact::Defense);
    run(&mut world, 31);
    assert_eq!(race(&world), 0.0);
}

/// The shipped map with rivals asleep.
fn atlantic() -> (World, [NodeId; 2]) {
    let world = World::new(scenario_defs().into(), 42);
    let nodes = &world.defs().scenario.nodes;
    let find = |key| nodes.ids().find(|id| nodes[*id].key == key);
    let frontiers = ["west_african_coast", "cape_outpost"].map(find);
    let frontiers = frontiers.map(|node| node.expect("it is in scenario.ron"));
    (world, frontiers)
}

#[test]
fn a_partition_leaves_each_frontier_to_the_nearer_country_until_one_of_them_breaks_it() {
    let (mut world, [coast, cape]) = atlantic();
    let propose = WorldCommand::ProposePact {
        country: BRITAIN,
        partner: PRUSSIA,
        pact: Pact::Partition,
    };
    // Prussia has no way to any frontier.
    let refused = world.submit(propose);
    assert_eq!(refused, Err(CommandRejection::NothingToDivide));

    let treaty = sign(&mut world, BRITAIN, FRANCE, Pact::Partition);
    let left_to = |world: &World, node| {
        let partitions = &world.state().diplomacy.partitions;
        partitions.get(&(treaty, node)).copied()
    };
    // On the map, Le Havre at (4, 18) is nearer to both than London and Liverpool in the north.
    assert_eq!([coast, cape].map(|n| left_to(&world, n)), [Some(FRANCE); 2]);

    let relations = |world: &World| world.explain_relations(BRITAIN, FRANCE, None);
    let before = relations(&world);
    let claim = |country, node| WorldCommand::ClaimFrontier { country, node };
    order(&mut world, claim(FRANCE, coast));
    assert!(world.state().diplomacy.treaties[treaty].is_in_force());
    order(&mut world, claim(BRITAIN, cape));
    assert!(!world.state().diplomacy.treaties[treaty].is_in_force());
    run(&mut world, 1);
    assert_eq!([coast, cape].map(|n| left_to(&world, n)), [None; 2]);
    // 5 points of the treaty, and 15 for a broken word.
    assert!((before - relations(&world) - 20.0).abs() < 1.0);
    let last = world.state().log.iter().map(|entry| entry.interrupt);
    assert!(last
        .into_iter()
        .any(|e| e == Interrupt::TreatyEnded(treaty)));
}
