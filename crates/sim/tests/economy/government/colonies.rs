//! Frontiers: claimed, supplied, administered, and one day part of a country.

use defs::{
    BuildingTypeId, Cause, Control, LawEffect, Posting, StartBuilding, StartPop, WorldCommand,
};
use sim::CommandRejection;

use super::*;
use crate::common::run;
use crate::setup::*;

const IRONWORKS: BuildingTypeId = BuildingTypeId(1);

fn claim(country: CountryId, node: NodeId) -> WorldCommand {
    WorldCommand::ClaimFrontier { country, node }
}

fn abandon(country: CountryId, node: NodeId) -> WorldCommand {
    WorldCommand::AbandonColony { country, node }
}

fn start(node: NodeId, building: BuildingTypeId, method: defs::MethodId) -> StartBuilding {
    StartBuilding {
        node,
        building,
        method,
        level: 1,
    }
}

/// Mines are the ports of the fixture. With one at London and one at the Cape, ships can sail
/// between them, and a colony has all the coal it needs: 4 a month, of the 30 a week dug there.
fn colonial(change: impl FnOnce(&mut Defs)) -> World {
    world(|defs| {
        freeze_population(defs);
        for node in [LONDON, CAPE] {
            let mine = start(node, COAL_MINE, HAND_MINING);
            defs.scenario.buildings.push(mine);
        }
        defs.governance.colonization.supplies = vec![amount(COAL, 4.0)];
        change(defs);
    })
}

/// Days from the last count to the next, starting on 1 January 1836.
const MONTHS: [u32; 10] = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31];

#[test]
fn a_colony_takes_bureaucracy_and_goods_until_it_joins_its_country() {
    let mut world = colonial(|_| ());
    // 40,000 clerks at 3 per 1,000, 30% more for puddling, and 65,000 people at 0.6 per 1,000.
    assert_close(world.explain_bureaucracy(BRITAIN, None), 156.0 - 39.0);
    order(&mut world, claim(BRITAIN, CAPE));
    let mut materials = 0.0;
    for (month, days) in (1..).zip(MONTHS) {
        assert_eq!(world.state().nodes.owner[CAPE], None);
        for _ in 0..days {
            run(&mut world, 1);
            if world.state().days_elapsed.is_multiple_of(7) {
                let posted = &world.state().countries.ledger[BRITAIN].posted;
                materials += posted[Posting::ConstructionMaterials as usize];
            }
            let treasury = world.state().countries.treasury[BRITAIN];
            assert_close(world.explain_treasury(BRITAIN, None), treasury);
        }
        if month < 10 {
            let progress = world.explain_colony_progress(CAPE, None);
            assert_close(progress, f64::from(month) * 0.1);
            let mut terms = Vec::new();
            let left = world.explain_bureaucracy(BRITAIN, Some(&mut terms));
            assert_close(left, 97.0);
            let colony = terms.last().expect("the colony is a term");
            assert_eq!(
                (colony.cause, colony.amount),
                (Cause::ColonyAt(CAPE), -20.0)
            );
        }
    }
    // Ten months of 4 coal at 2.5 to 17.5 pounds.
    assert!((-700.0..=-100.0).contains(&materials), "{materials}");
    let state = world.state();
    assert_eq!(state.nodes.owner[CAPE], Some(BRITAIN));
    assert_eq!(state.nodes.colony[CAPE], None);
    // Its 3,000 people are now governed like everyone else.
    assert_close(world.explain_bureaucracy(BRITAIN, None), 117.0 - 1.8);
    assert_eq!(world.submit(build(CAPE, COAL_MINE)), Ok(()));
}

#[test]
fn growth_follows_bureaucracy_supplies_techs_and_laws() {
    let month = |change: &dyn Fn(&mut Defs)| {
        let mut world = colonial(change);
        order(&mut world, claim(BRITAIN, CAPE));
        run(&mut world, 31);
        world.explain_colony_growth(CAPE, None)
    };
    // 156 less 146 leaves half of the 20 it needs.
    let short = month(&|defs| {
        defs.governance.administration.per_thousand_governed = 146.0 / 65.0;
    });
    assert_close(short, 0.05);
    let overstretched = month(&|defs| {
        defs.governance.administration.per_thousand_governed = 3.0;
    });
    assert_eq!(overstretched, 0.0);
    // Nobody at the Cape has any iron, and no other good replaces it.
    let without_iron = month(&|defs| {
        let supplies = &mut defs.governance.colonization.supplies;
        supplies.push(amount(IRON, 1.0));
    });
    assert_eq!(without_iron, 0.0);
    let drilled = month(&|defs| defs.scenario.countries[BRITAIN].techs.push(DRILL));
    assert_close(drilled, 0.17);
    let encouraged = month(&|defs| {
        let governance = &mut defs.governance;
        governance.laws[HOME_RULE].effect = LawEffect::Colonial {
            growth: 1.5,
            bureaucracy: 1.0,
        };
        governance.starting_laws.colonial = HOME_RULE;
    });
    assert_close(encouraged, 0.15);
}

#[test]
fn two_colonies_share_the_bureaucracy_of_their_country() {
    let paris = NodeId(2);
    let mut world = colonial(|defs| {
        defs.scenario.nodes[paris].control = Control::Frontier;
        // 156 less 126 leaves 30: enough for one colony, and three quarters of two.
        defs.governance.administration.per_thousand_governed = 126.0 / 65.0;
    });
    for node in [CAPE, paris] {
        order(&mut world, claim(BRITAIN, node));
    }
    run(&mut world, 31);
    for node in [CAPE, paris] {
        assert_close(world.explain_colony_growth(node, None), 0.075);
    }
    assert_close(world.explain_bureaucracy(BRITAIN, None), -10.0);
}

#[test]
fn a_law_against_colonies_stops_the_work_and_the_purchases() {
    let mut world = colonial(|_| ());
    order(&mut world, claim(BRITAIN, CAPE));
    run(&mut world, 31);
    enact(&mut world, HOME_RULE);
    run(&mut world, 60);
    assert_close(world.explain_colony_progress(CAPE, None), 0.1);
    assert_eq!(world.explain_colony_growth(CAPE, None), 0.0);
    // Holding on to it costs twice as much under this law.
    assert_close(world.explain_bureaucracy(BRITAIN, None), 117.0 - 40.0);
    let colony = world.state().nodes.colony[CAPE].clone();
    run(&mut world, 60);
    assert_eq!(world.state().nodes.colony[CAPE], colony);
}

#[test]
fn supplies_reach_a_colony_by_sea() {
    let mut world = colonial(|defs| {
        // Nobody at the Cape digs coal or wants any, but its ironworks counts as a port.
        defs.scenario.buildings.pop();
        let ironworks = start(CAPE, IRONWORKS, SMELTING);
        defs.scenario.buildings.push(ironworks);
        let mut quays = defs.economy.freight.berths[0].clone();
        quays.building = IRONWORKS;
        defs.economy.freight.berths.push(quays);
        defs.professions[LABORERS].luxury_needs.clear();
        defs.scenario.pops.push(StartPop {
            node: LONDON,
            profession: LABORERS,
            size: 5000,
            enslaved: false,
        });
        // 2.2 pounds for the 2 tons of a unit over 11,000 km.
        defs.link_modes[defs::LinkModeId(1)].cost_per_ton_km = 0.0001;
    });
    order(&mut world, claim(BRITAIN, CAPE));
    // The voyage takes 55 days, so nothing can have arrived at the second count.
    run(&mut world, 60);
    assert_eq!(world.explain_colony_progress(CAPE, None), 0.0);
    run(&mut world, 60);
    assert!(world.explain_colony_progress(CAPE, None) > 0.0);
}

#[test]
fn an_abandoned_colony_frees_its_bureaucracy_and_starts_over() {
    let mut world = colonial(|defs| {
        // A road from Paris, so that France can reach the Cape as well.
        let mut road = defs.scenario.links[ROAD].clone();
        (road.from, road.to) = (NodeId(2), CAPE);
        defs.scenario.links.push(road);
    });
    // Both fit on the first day. The first order counts.
    order(&mut world, claim(BRITAIN, CAPE));
    order(&mut world, claim(FRANCE, CAPE));
    run(&mut world, 31);
    let colony = world.state().nodes.colony[CAPE].as_ref();
    assert_eq!(colony.map(|colony| colony.country), Some(BRITAIN));
    let refused = Err(CommandRejection::NoColony);
    assert_eq!(world.submit(abandon(FRANCE, CAPE)), refused);

    order(&mut world, abandon(BRITAIN, CAPE));
    run(&mut world, 1);
    assert_eq!(world.state().nodes.colony[CAPE], None);
    assert_close(world.explain_bureaucracy(BRITAIN, None), 117.0);
    order(&mut world, claim(FRANCE, CAPE));
    run(&mut world, 1);
    assert_eq!(world.explain_colony_progress(CAPE, None), 0.0);
}

#[test]
fn a_claim_needs_a_free_frontier_within_reach_and_a_law_that_allows_it() {
    let mut landlocked = world(|_| ());
    let before = landlocked.state_hash();
    // The Cape has no port, so no ship can land there.
    let out_of_reach = Err(CommandRejection::OutOfReach);
    assert_eq!(landlocked.submit(claim(BRITAIN, CAPE)), out_of_reach);
    assert_eq!(landlocked.state_hash(), before);

    let mut world = colonial(|_| ());
    let before = world.state_hash();
    let cases = [
        (claim(CountryId(2), CAPE), CommandRejection::UnknownCountry),
        (claim(BRITAIN, NodeId(4)), CommandRejection::UnknownNode),
        (claim(BRITAIN, WIGAN), CommandRejection::NotAFrontier),
        (claim(FRANCE, CAPE), CommandRejection::OutOfReach),
        (abandon(BRITAIN, CAPE), CommandRejection::NoColony),
        (abandon(BRITAIN, NodeId(4)), CommandRejection::UnknownNode),
    ];
    for (command, rejection) in cases {
        assert_eq!(world.submit(command), Err(rejection), "{command:?}");
    }
    assert_eq!(world.state_hash(), before);

    enact(&mut world, HOME_RULE);
    run(&mut world, 1);
    let forbidden = Err(CommandRejection::ColoniesForbidden);
    assert_eq!(world.submit(claim(BRITAIN, CAPE)), forbidden);
    let mut world = colonial(|_| ());
    order(&mut world, claim(BRITAIN, CAPE));
    run(&mut world, 1);
    let taken = Err(CommandRejection::AlreadyClaimed);
    assert_eq!(world.submit(claim(BRITAIN, CAPE)), taken);
}

#[test]
fn britain_can_colonize_west_africa_with_what_its_ships_bring() {
    let mut world = World::new(scenario_defs().into(), 42);
    let nodes = &world.defs().scenario.nodes;
    let coast = nodes
        .ids()
        .find(|id| nodes[*id].key == "west_african_coast");
    let coast = coast.expect("the coast is in scenario.ron");
    order(&mut world, claim(BRITAIN, coast));
    run(&mut world, 1);
    let spare = world.explain_bureaucracy(BRITAIN, None);
    // At 4% a month, 25 months are the least it can take.
    run(&mut world, 700);
    assert_eq!(world.state().nodes.owner[coast], None);
    let progress = world.explain_colony_progress(coast, None);
    assert!(progress > 0.5, "{progress}");
    run(&mut world, 1100);
    assert_eq!(world.state().nodes.owner[coast], Some(BRITAIN));
    assert!(world.explain_bureaucracy(BRITAIN, None) > spare);
}
