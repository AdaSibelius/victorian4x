//! How rivals fight, and how they make peace.

use defs::StartForce;

use super::super::peace::wigan_occupied;
use super::*;
use sim::Treaty;

/// Britain goes to war with France, which has an army of 30 at Paris and 4 ships.
fn war_with_france(british_army: u16) -> (World, FormationId, FormationId) {
    let mut world = awake(|_| {});
    let army = raise(&mut world, FRANCE, ARMY, 30);
    let fleet = raise(&mut world, FRANCE, SHIP, 4);
    if british_army > 0 {
        raise(&mut world, BRITAIN, ARMY, british_army);
    }
    war_for(&mut world, &[Demand::Reparations]);
    (world, army, fleet)
}

#[test]
fn a_rival_lands_behind_its_fleet_takes_the_enemy_capital_and_is_paid_for_peace() {
    let (mut world, army, fleet) = war_with_france(0);
    let missions = |world: &World| {
        let missions = &world.state().forces.formations.mission;
        [army, fleet].map(|id| missions[id])
    };
    // The fleet sails on 1 February, and the army lands behind it. No way leads from Paris to the
    // front at Wigan.
    run(&mut world, 25);
    let landing = front_at(&world, PARIS);
    assert_eq!(
        missions(&world),
        [Mission::Front(landing), Mission::SeaLane(CHANNEL)].map(Some)
    );
    let taken = await_event(&mut world, 200, |e| {
        matches!(e, Interrupt::NodeTaken { .. })
    });
    let by = FRANCE;
    assert_eq!(taken, Interrupt::NodeTaken { node: LONDON, by });
    // Everyone in Britain lives in London, so France can dictate what it wants.
    await_event(&mut world, 62, |e| e == Interrupt::PeaceSigned(WAR));
    let state = world.state();
    let paid = Treaty {
        terms: TreatyTerms::Reparations,
        countries: [FRANCE, BRITAIN],
        // For 260 weeks.
        phase: TreatyPhase::InForce {
            until: Some(state.days_elapsed + 260 * 7),
        },
    };
    assert!(state.diplomacy.treaties.contains(&paid));
    assert_eq!(state.holder(LONDON), Some(BRITAIN));
    run(&mut world, 31);
    assert_eq!(missions(&world), [None, None]);
}

#[test]
fn a_rival_takes_an_army_that_lost_half_its_men_off_the_front_to_recover() {
    let mut world = awake(|defs| defs.diplomacy.fronts.losses_per_day = 0.08);
    let army = raise(&mut world, FRANCE, ARMY, 30);
    raise(&mut world, FRANCE, SHIP, 4);
    raise(&mut world, BRITAIN, ARMY, 8);
    war_for(&mut world, &[Demand::Reparations]);
    let army = |world: &World| {
        let formations = &world.state().forces.formations;
        (formations.mission[army], formations.strength[army])
    };
    let spent = |world: &World| {
        let (mission, strength) = army(world);
        mission.is_some() && strength < 0.5
    };
    let mut days = 0;
    while !spent(&world) {
        run(&mut world, 1);
        days += 1;
        assert!(days < 100, "{:?}", army(&world));
    }
    // Until the first of a month, when rivals act.
    while army(&world).0.is_some() {
        run(&mut world, 1);
        days += 1;
        assert!(days < 131, "{:?}", army(&world));
    }
    let (_, spent) = army(&world);
    // Long before the fifth of its strength at which any army gives up by itself.
    assert!(spent > 0.25, "{spent}");
    run(&mut world, 14);
    let (_, rested) = army(&world);
    assert!(rested > spent, "{spent} to {rested}");
}

#[test]
fn a_rival_does_not_attack_what_it_cannot_beat() {
    // Landing halves the 30 of France.
    let (mut world, army, fleet) = war_with_france(20);
    run(&mut world, 90);
    let missions = &world.state().forces.formations.mission;
    assert_eq!(missions[army], None);
    // Its fleet has nothing to fear, and blockades London.
    assert_eq!(missions[fleet], Some(Mission::SeaLane(CHANNEL)));
    assert!(world.explain_blockade(CHANNEL, None) > 0.9);
}

#[test]
fn a_beaten_rival_grants_what_the_war_was_about() {
    // An army of 30 takes Wigan in the 60 days that this lasts.
    let mut world = wigan_occupied(|defs| defs.ai.enabled = true);
    run(&mut world, 31);
    assert!(happened(&world, |e| e == Interrupt::PeaceSigned(WAR)));
    assert_eq!(world.state().nodes.owner[WIGAN], Some(BRITAIN));
}

#[test]
fn a_war_that_nobody_wins_ends_when_both_are_tired_of_it() {
    // Neither side has any forces, so the score stays at 0 and only time counts.
    let mut world = awake(|_| {});
    war_for(&mut world, &[Demand::Cession(WIGAN)]);
    let offer = Interrupt::PeaceOffered {
        war: WAR,
        by: FRANCE,
    };
    let days = |world: &World| {
        let WarPhase::Fought { since } = world.state().diplomacy.wars[WAR].phase else {
            panic!("the war goes on");
        };
        world.state().days_elapsed - since
    };
    await_event(&mut world, 400, |e| e == offer);
    // Within a week after its patience of six months is at an end.
    assert!((180..=187).contains(&days(&world)), "{}", days(&world));
    let country = BRITAIN;
    order(&mut world, WorldCommand::AcceptPeace { country, war: WAR });
    assert!(!at_war(&world));
    assert_eq!(world.state().nodes.owner[WIGAN], Some(FRANCE));
}

#[test]
fn a_rival_calls_its_forces_home_in_peace_even_from_its_treaty_port() {
    let mut world = awake(|_| {});
    let forces = [ARMY, SHIP].map(|design| raise(&mut world, FRANCE, design, 1));
    let play = WorldCommand::StartPlay {
        country: FRANCE,
        target: BRITAIN,
        demands: demands(&[Demand::TreatyPort(LONDON)]),
    };
    order(&mut world, play);
    let (country, war) = (BRITAIN, WAR);
    order(&mut world, WorldCommand::Concede { country, war });
    let at = |world: &World, node| {
        let formations = &world.state().forces.formations;
        forces.map(|id| formations.node[id] == node && formations.voyage[id].is_none())
    };
    for force in forces {
        submit(&mut world, send(FRANCE, force, LONDON));
    }
    // It is the middle of January, and rivals act on the first of a month.
    run(&mut world, 10);
    assert_eq!(at(&world, LONDON), [true; 2]);
    run(&mut world, 31);
    assert_eq!(at(&world, PARIS), [true; 2]);
}

#[test]
fn a_rival_with_armies_enough_attacks_in_two_places_at_once() {
    // The road from Wigan and the sea from Paris both lead to London, which nobody defends.
    let mut world = awake(|defs| {
        let armies = [WIGAN, PARIS].map(|node| StartForce {
            node,
            parts: army(),
            count: 10,
        });
        defs.scenario.forces = armies.to_vec();
    });
    raise(&mut world, FRANCE, SHIP, 4);
    war_for(&mut world, &[Demand::Reparations]);
    // It gives its orders on 1 February.
    run(&mut world, 25);
    let state = world.state();
    let missions: Vec<Option<Mission>> = state.forces.formations.mission.iter().copied().collect();
    let front_from = |node| {
        let fronts = &state.diplomacy.fronts;
        let mut ids = fronts.ids();
        let found = ids.find(|id| fronts[*id].open && fronts[*id].ends.contains(&node));
        Some(Mission::Front(found.expect("there is a front")))
    };
    let fleet = Some(Mission::SeaLane(CHANNEL));
    assert_eq!(missions, [front_from(WIGAN), front_from(PARIS), fleet]);
}
