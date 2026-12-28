//! Treaty ports: free trade and a harbor for those who won them.

use sim::CommandRejection;

use super::*;

#[test]
fn a_treaty_port_takes_goods_without_duty_and_receives_fleets() {
    let mut world = theater(|defs| defs.economy.freight.starting_tariff = 0.5);
    let fleet = raise(&mut world, BRITAIN, SHIP, 1);
    order(
        &mut world,
        WorldCommand::StartPlay {
            country: BRITAIN,
            target: FRANCE,
            demands: demands(&[Demand::TreatyPort(PARIS)]),
        },
    );
    let country = FRANCE;
    order(&mut world, WorldCommand::Concede { country, war: WAR });
    let treaties = &world.state().diplomacy.treaties;
    let port = treaties
        .ids()
        .find(|id| treaties[*id].terms == TreatyTerms::TreatyPort(PARIS));
    let port = port.expect("France granted it");
    order(&mut world, send(BRITAIN, fleet, PARIS));
    run(&mut world, 10);
    assert_eq!(world.state().forces.formations.node[fleet], PARIS);
    let end = |country| WorldCommand::EndTreaty {
        country,
        treaty: port,
    };
    let bound = Err(CommandRejection::UnknownTreaty);
    assert_eq!(world.submit(end(FRANCE)), bound);
    order(&mut world, end(BRITAIN));
    let voyage = world.state().forces.formations.voyage[fleet];
    assert_eq!(voyage.map(|voyage| voyage.to), Some(LONDON));
}

#[test]
fn goods_of_the_winner_enter_a_treaty_port_free_of_duty() {
    let mut world = theater(|defs| {
        defs.professions[CLERKS].basic_needs = vec![amount(COAL, 1.0)];
        defs.economy.population.savings_weeks = 500.0;
        for mode in defs.link_modes.iter_mut() {
            mode.cost_per_ton_km = 1e-5;
        }
    });
    // Pounds of duty on each shipment that leaves London for Paris in eight weeks.
    let duties = |world: &mut World| {
        let mut pounds = Vec::new();
        for _ in 0..56 {
            world.tick_day();
            let state = world.state();
            let shipments = state.shipments.iter();
            let sent = shipments.filter(|s| s.departed == state.days_elapsed);
            let abroad = sent.filter(|s| (s.from, s.to) == (LONDON, PARIS));
            pounds.extend(abroad.filter_map(|s| s.duty).map(|duty| duty.pounds));
        }
        pounds
    };
    let before = duties(&mut world.clone());
    assert!(!before.is_empty() && before.iter().all(|pounds| *pounds > 0.0));
    let country = BRITAIN;
    let play = WorldCommand::StartPlay {
        country,
        target: FRANCE,
        demands: demands(&[Demand::TreatyPort(PARIS)]),
    };
    order(&mut world, play);
    let country = FRANCE;
    order(&mut world, WorldCommand::Concede { country, war: WAR });
    let after = duties(&mut world);
    assert!(!after.is_empty() && after.iter().all(|pounds| *pounds == 0.0));
}

#[test]
fn a_treaty_port_ends_when_the_node_goes_to_another_country() {
    let mut world = theater(|_| {});
    let claims = [
        (BRITAIN, Demand::TreatyPort(WIGAN)),
        (PRUSSIA, Demand::Cession(WIGAN)),
    ];
    for (at, (country, demand)) in (0..).zip(claims) {
        let play = WorldCommand::StartPlay {
            country,
            target: FRANCE,
            demands: demands(&[demand]),
        };
        order(&mut world, play);
        let (country, war) = (FRANCE, WarId(at));
        order(&mut world, WorldCommand::Concede { country, war });
        let treaties = &world.state().diplomacy.treaties;
        let port = |t: &&sim::Treaty| t.terms == TreatyTerms::TreatyPort(WIGAN);
        let port = treaties.iter().find(port).expect("Britain won it");
        assert_eq!(port.is_in_force(), at == 0);
    }
    assert_eq!(world.state().nodes.owner[WIGAN], Some(PRUSSIA));
}
