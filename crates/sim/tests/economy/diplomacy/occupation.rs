//! What an enemy army or fleet cuts off: public service, migration, and the way overseas.

use defs::Posting;
use sim::{CommandRejection, Source};

use super::peace::wigan_occupied;
use super::*;

#[test]
fn nobody_pays_for_public_service_in_an_occupied_node() {
    // Smelting without a product is a public service.
    let change = |defs: &mut Defs| {
        defs.methods[SMELTING].outputs.clear();
        staff_the_ironworks(defs);
    };
    let paid_by = |world: &World| {
        let ledger = &world.state().countries.ledger;
        let wages = (Posting::PublicWages, Source::Building(WIGAN_IRONWORKS));
        [BRITAIN, FRANCE].map(|country| ledger[country].sources.contains_key(&wages))
    };
    let mut peaceful = theater(change);
    run(&mut peaceful, 60);
    assert_eq!(paid_by(&peaceful), [false, true]);
    assert_eq!(paid_by(&wigan_occupied(change)), [false, false]);
}

#[test]
fn people_do_not_migrate_across_the_front() {
    let change = |defs: &mut Defs| {
        defs.scenario.links.push(LinkDef {
            from: PARIS,
            to: WIGAN,
            mode: LinkModeId(0),
            distance_km: 320.0,
            level: 1,
        });
        // Wigan has more coal for each of its people than Paris.
        defs.professions[LABORERS].basic_needs = vec![amount(COAL, 1.0)];
        let rules = &mut defs.economy.population;
        rules.births_per_year = 0.0;
        rules.deaths_per_year = 0.0;
        rules.hunger_deaths_per_year = 0.0;
        rules.migration_per_month = 0.2;
    };
    // People who moved to or from Wigan in ten weeks.
    let moved = |world: &mut World| {
        let people = |world: &World| world.state().pops.size[WIGAN_LABORERS];
        let before = people(world);
        weeks(world, 10);
        (people(world) - before).abs()
    };
    assert!(moved(&mut theater(change)) > 1.0);
    assert_eq!(moved(&mut wigan_occupied(change)), 0.0);
}

#[test]
fn an_army_cannot_cross_a_sea_that_the_enemy_closed() {
    // The only way from London to the Cape.
    let lane = LinkId(2);
    let mut world = theater(|defs| defs.scenario.links[lane].distance_km = 100.0);
    sign(&mut world, BRITAIN, PRUSSIA, Pact::Transit);
    let army = raise(&mut world, BRITAIN, ARMY, 1);
    let fleet = raise(&mut world, FRANCE, SHIP, 2);
    order(&mut world, assign(FRANCE, fleet, Mission::SeaLane(lane)));
    let overseas = send(BRITAIN, army, CAPE);
    assert_eq!(world.clone().submit(overseas), Ok(()));
    war_for(&mut world, &[Demand::Reparations]);
    assert_eq!(world.state().links.open[lane], 0.0);
    assert_eq!(world.submit(overseas), Err(CommandRejection::NoWay));
}

/// Britain's only node falls to France, whose army of 40,000 attacks from Paris, while the only
/// British army is a guest at the Cape. Then Prussia sends it away.
fn london_lost_and_its_army_expelled() -> (World, FormationId, FormationId) {
    let mut world = theater(|defs| {
        defs.scenario.links[LinkId(2)].distance_km = 100.0;
        defs.diplomacy.plays.truce_days = 1;
        defs.diplomacy.recovery.recruits_per_week = 0.0;
    });
    let treaty = sign(&mut world, PRUSSIA, BRITAIN, Pact::Transit);
    let guests = raise(&mut world, BRITAIN, ARMY, 1);
    submit(&mut world, send(BRITAIN, guests, CAPE));
    let landing = raise(&mut world, FRANCE, ARMY, 40);
    let fleet = raise(&mut world, FRANCE, SHIP, 2);
    order(&mut world, assign(FRANCE, fleet, Mission::SeaLane(CHANNEL)));
    run(&mut world, 60);
    war_for(&mut world, &[Demand::Reparations]);
    let front = front_at(&world, PARIS);
    order(&mut world, assign(FRANCE, landing, Mission::Front(front)));
    run(&mut world, 60);
    assert_eq!(world.state().holder(LONDON), Some(FRANCE));
    let formations = &world.state().forces.formations;
    assert_eq!(
        (formations.node[guests], formations.strength[guests]),
        (CAPE, 1.0)
    );

    let country = PRUSSIA;
    order(&mut world, WorldCommand::EndTreaty { country, treaty });
    (world, guests, landing)
}

#[test]
fn an_army_with_nowhere_to_go_is_scattered_and_has_to_be_raised_again() {
    let (world, guests, _) = london_lost_and_its_army_expelled();
    let formations = &world.state().forces.formations;
    assert_eq!(
        (formations.node[guests], formations.strength[guests]),
        (LONDON, 0.0)
    );
    assert_eq!(formations.voyage[guests], None);
}

#[test]
fn a_country_whose_army_is_scattered_has_nothing_left_to_lose_in_battle() {
    let (mut world, _, landing) = london_lost_and_its_army_expelled();
    let white_peace = WorldCommand::OfferPeace {
        country: BRITAIN,
        war: WAR,
        demands: demands(&[]),
    };
    order(&mut world, white_peace);
    let country = FRANCE;
    order(&mut world, WorldCommand::AcceptPeace { country, war: WAR });
    run(&mut world, 5);
    let play = WorldCommand::StartPlay {
        country,
        target: BRITAIN,
        demands: demands(&[Demand::Reparations]),
    };
    order(&mut world, play);
    let war = WarId(1);
    order(&mut world, WorldCommand::DeclareWar { country, war });
    let front = Mission::Front(front_at(&world, PARIS));
    order(&mut world, assign(FRANCE, landing, front));
    run(&mut world, 3);
    // Only the people of London fight for it.
    let sides = &world.state().diplomacy.wars[war].sides;
    assert!(sides[0].losses > 0.0);
    assert_eq!(sides[1].losses, 0.0);
}
