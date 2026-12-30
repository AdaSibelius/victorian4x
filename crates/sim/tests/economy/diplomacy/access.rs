//! What a transit pact opens to the goods, fleets, and armies of another country.

use sim::CommandRejection;

use super::*;

#[test]
fn a_transit_pact_opens_ports_and_supplies_and_closes_them_when_it_ends() {
    let mut world = theater(|defs| defs.military.armies.supplies = vec![amount(COAL, 7.0)]);
    let fleet = raise(&mut world, BRITAIN, SHIP, 1);
    let army = raise(&mut world, BRITAIN, ARMY, 1);
    for formation in [fleet, army] {
        let abroad = send(BRITAIN, formation, PARIS);
        let refused = Err(CommandRejection::NotInControl);
        assert_eq!(world.submit(abroad), refused);
    }
    let treaty = sign(&mut world, FRANCE, BRITAIN, Pact::Transit);
    for formation in [fleet, army] {
        submit(&mut world, send(BRITAIN, formation, PARIS));
    }
    run(&mut world, 30);
    let formations = &world.state().forces.formations;
    assert_eq!([fleet, army].map(|id| formations.node[id]), [PARIS; 2]);
    // The mine of Paris supplies the army, whose stores would last two weeks.
    assert!(formations.stores[army][COAL] > 0.0);
    let posted = &world.state().countries.ledger[BRITAIN].sources;
    let paid = posted
        .keys()
        .any(|(_, source)| *source == sim::Source::Formation(army));
    assert!(paid, "Britain pays for its army abroad");

    let country = FRANCE;
    order(&mut world, WorldCommand::EndTreaty { country, treaty });
    let voyages = &world.state().forces.formations.voyage;
    for formation in [fleet, army] {
        assert_eq!(voyages[formation].map(|voyage| voyage.to), Some(LONDON));
    }
    run(&mut world, 30);
    let formations = &world.state().forces.formations;
    assert_eq!([fleet, army].map(|id| formations.node[id]), [LONDON; 2]);
}

/// Whether coal from Prussian Paris gets to Wigan by way of British London in ten weeks. Prussia is
/// the only great power.
fn coal_passes_london(pact: Option<Pact>) -> bool {
    let mut world = theater(|defs| {
        defs.scenario.nodes[PARIS].control = Control::Country(PRUSSIA);
        defs.scenario.countries[PRUSSIA].capital = PARIS;
        defs.scenario.countries[FRANCE].capital = WIGAN;
        defs.scenario.buildings.retain(|building| {
            building.node == PARIS || (building.node == LONDON && building.building == COAL_MINE)
        });
        // Only Wigan wants more coal than there is.
        for pop in defs
            .scenario
            .pops
            .iter_mut()
            .filter(|pop| pop.node != WIGAN)
        {
            pop.size = 2000;
        }
        defs.professions[LABORERS].basic_needs = vec![amount(COAL, 2.0)];
        defs.professions[LABORERS].luxury_needs.clear();
        for mode in defs.link_modes.iter_mut() {
            mode.cost_per_ton_km = 1e-5;
        }
        defs.economy.freight.starting_tariff = 0.0;
        defs.diplomacy.crises.great_powers = 1;
        defs.military.armies.supplies.clear();
        defs.scenario.forces = vec![defs::StartForce {
            node: PARIS,
            parts: army(),
            count: 100,
        }];
        defs.economy.population.savings_weeks = 500.0;
    });
    if let Some(pact) = pact {
        sign(&mut world, PRUSSIA, BRITAIN, pact);
    }
    let mut passed = false;
    for _ in 0..70 {
        world.tick_day();
        let mut shipments = world.state().shipments.iter();
        passed |= shipments.any(|s| (s.from, s.to) == (PARIS, WIGAN));
    }
    passed
}

#[test]
fn goods_cross_a_third_country_only_with_its_leave() {
    assert!(!coal_passes_london(None));
    assert!(!coal_passes_london(Some(Pact::Trade)));
    for pact in [Pact::Transit, Pact::Protection, Pact::CustomsUnion] {
        assert!(coal_passes_london(Some(pact)), "{pact:?}");
    }
}
