//! Battles on land: what an army is worth, and where the line goes.

use defs::Cause;
use sim::CommandRejection;

use super::*;

/// Britain at war with France for Wigan, with an army of `count` thousands that attacks from
/// London.
fn attack_on_wigan(count: u16, change: impl FnOnce(&mut Defs)) -> (World, FormationId, FrontId) {
    let mut world = theater(change);
    let army = raise(&mut world, BRITAIN, ARMY, count);
    // Readiness rises from 0.6 toward 1.
    run(&mut world, 60);
    war_for(&mut world, &[Demand::Cession(WIGAN)]);
    let front = front_at(&world, WIGAN);
    order(&mut world, assign(BRITAIN, army, Mission::Front(front)));
    (world, army, front)
}

fn factor(world: &World, army: FormationId, cause: Cause) -> f64 {
    let mut terms = Vec::new();
    world.explain_power(army, Some(&mut terms));
    let term = terms.iter().find(|term| term.cause == cause);
    let factor = term.expect("it is a factor of power").factor;
    factor.expect("it scales what comes before")
}

#[test]
fn an_attack_takes_a_node_and_its_owner_can_take_it_back() {
    let (mut world, army, front) = attack_on_wigan(10, |_| {});
    // 10 of power against a militia of 0.05 * 25: 0.1 * (10 - 1.25) / 11.25 of the way a day.
    let advance = world.explain_advance(front, None);
    assert!((advance - 0.1 * 8.75 / 11.25).abs() < 1e-3, "{advance}");
    let mut days = 1;
    while world.state().holder(WIGAN) == Some(FRANCE) {
        world.tick_day();
        days += 1;
        assert!(days < 40, "the line stands still");
    }
    assert_eq!(days, 13);
    let state = world.state();
    assert_eq!(state.nodes.owner[WIGAN], Some(FRANCE));
    assert_eq!(state.governor(WIGAN), None);
    assert!(!state.diplomacy.fronts[front].open);
    assert_eq!(state.forces.formations.mission[army], None);
    // It lost strength, and marches in.
    assert!(state.forces.formations.strength[army] < 1.0);
    submit(&mut world, send(BRITAIN, army, WIGAN));
    run(&mut world, 30);
    assert_eq!(world.state().forces.formations.node[army], WIGAN);

    // Nobody but its garrison defends an occupied node.
    order(&mut world, send(BRITAIN, army, LONDON));
    run(&mut world, 30);
    let relief = raise(&mut world, FRANCE, ARMY, 10);
    let paris_front = front_at(&world, PARIS);
    let ends = world.state().diplomacy.fronts[paris_front].ends;
    assert_eq!(ends, [LONDON, PARIS]);
    // No link joins Paris and Wigan, so France has to come by sea, which it does not control.
    order(
        &mut world,
        assign(FRANCE, relief, Mission::Front(paris_front)),
    );
    assert_eq!(world.explain_attack(paris_front, 1, None), 0.0);
}

#[test]
fn a_recaptured_node_returns_to_its_owner() {
    // A road from Paris to Wigan.
    let (mut world, army, front) = attack_on_wigan(10, |defs| {
        defs.scenario.links.push(LinkDef {
            from: PARIS,
            to: WIGAN,
            mode: LinkModeId(0),
            distance_km: 320.0,
            level: 1,
        });
    });
    while world.state().diplomacy.fronts[front].open {
        world.tick_day();
    }
    let holder = world.state().holder(WIGAN);
    assert_eq!(holder, Some(BRITAIN));
    let relief = raise(&mut world, FRANCE, ARMY, 10);
    let back = front_at(&world, PARIS);
    let link = |id| world.state().diplomacy.fronts[id].link;
    let fronts = world.state().diplomacy.fronts.ids();
    let back = fronts
        .filter(|id| world.state().diplomacy.fronts[*id].open)
        .find(|id| link(*id) == LinkId(3))
        .unwrap_or(back);
    order(&mut world, assign(FRANCE, relief, Mission::Front(back)));
    run(&mut world, 60);
    assert_eq!(world.state().holder(WIGAN), Some(FRANCE));
    assert!(world.state().diplomacy.occupied.is_empty());
    assert_eq!(world.state().governor(WIGAN), Some(FRANCE));
    assert_eq!(world.state().forces.formations.node[army], LONDON);
}

/// How far the line went in ten days.
fn ten_days(count: u16, change: impl FnOnce(&mut Defs)) -> (f64, World, FormationId) {
    let (mut world, army, front) = attack_on_wigan(count, change);
    let start = world.state().diplomacy.fronts[front].position;
    run(&mut world, 10);
    let went = world.state().diplomacy.fronts[front].position - start;
    (went, world, army)
}

#[test]
fn men_arms_readiness_and_supplies_each_decide_how_far_an_army_gets() {
    let (full, world, army) = ten_days(3, |_| {});
    assert_eq!(factor(&world, army, Cause::Firepower), 1.0);
    assert!(factor(&world, army, Cause::Readiness) > 0.99);
    assert_eq!(factor(&world, army, Cause::SuppliesAtHand), 1.0);

    let (fewer_men, ..) = ten_days(2, |_| {});
    let (worse_arms, world, army) = ten_days(3, |defs| {
        defs.components[ComponentId(5)].kind = defs::ComponentKind::Infantry {
            soldiers: 1000,
            firepower: 0.6,
        };
    });
    assert_eq!(factor(&world, army, Cause::Firepower), 0.6);
    let (not_ready, world, army) = ten_days(3, |defs| {
        defs.military.supply.starting_readiness = 0.5;
        defs.military.supply.readiness_speed = 1e-4;
    });
    assert!(factor(&world, army, Cause::Readiness) < 0.51);
    // Nobody makes iron in London, and what the ironworks of Paris makes does not get there.
    let (hungry, world, army) = ten_days(3, |defs| {
        defs.military.armies.supplies = vec![amount(GRAIN, 1.0)];
        // Readiness suffers from hunger, too; here it does not.
        defs.military.supply.starting_readiness = 1.0;
        defs.military.supply.readiness_speed = 1e-6;
    });
    // Without anything to eat, 25% is left.
    assert_eq!(factor(&world, army, Cause::SuppliesAtHand), 0.25);
    assert!(factor(&world, army, Cause::Readiness) > 0.99);
    for worse in [fewer_men, worse_arms, not_ready, hungry] {
        assert!(worse < 0.9 * full, "{worse} of {full}");
    }
    // Three thousand hungry men are fewer than the people of Wigan can stop.
    assert_eq!(hungry, 0.0);
}

#[test]
fn a_garrison_holds_the_line_and_an_exhausted_army_gives_up() {
    let mut world = theater(|defs| {
        defs.diplomacy.fronts.losses_per_day = 0.1;
        // The people do not fight.
        defs.diplomacy.fronts.militia_per_thousand = 0.0;
        defs.diplomacy.recovery.recruits_per_week = 0.0;
    });
    let garrison = raise(&mut world, FRANCE, ARMY, 6);
    let treaty = sign(&mut world, FRANCE, BRITAIN, Pact::Transit);
    submit(&mut world, send(FRANCE, garrison, WIGAN));
    run(&mut world, 60);
    let country = FRANCE;
    order(&mut world, WorldCommand::EndTreaty { country, treaty });
    assert_eq!(world.state().forces.formations.node[garrison], WIGAN);

    let army = raise(&mut world, BRITAIN, ARMY, 5);
    run(&mut world, 60);
    war_for(&mut world, &[Demand::Cession(WIGAN)]);
    let front = front_at(&world, WIGAN);
    order(&mut world, assign(BRITAIN, army, Mission::Front(front)));
    let defense = world.explain_defense(front, 1, None);
    assert!(defense > world.explain_attack(front, 0, None));
    run(&mut world, 60);
    let state = world.state();
    assert_eq!(state.diplomacy.fronts[front].position, 0.0);
    // Whoever is weaker loses faster, and gives up below 20%.
    let strength = &state.forces.formations.strength;
    assert!(strength[army] < 0.2 && strength[garrison] > strength[army]);
    assert_eq!(state.forces.formations.mission[army], None);
    let tired = assign(BRITAIN, army, Mission::Front(front));
    assert_eq!(world.submit(tired), Err(CommandRejection::TooWeak));
}

#[test]
fn armies_and_fleets_take_only_missions_they_can_carry_out() {
    let mut world = theater(|_| {});
    let army = raise(&mut world, BRITAIN, ARMY, 1);
    let fleet = raise(&mut world, BRITAIN, SHIP, 1);
    let enemy = raise(&mut world, FRANCE, ARMY, 1);
    war_for(&mut world, &[Demand::Cession(WIGAN)]);
    let wigan = Mission::Front(front_at(&world, WIGAN));
    let wrong = [
        (
            assign(BRITAIN, enemy, wigan),
            CommandRejection::UnknownFormation,
        ),
        (
            assign(BRITAIN, fleet, wigan),
            CommandRejection::WrongMission,
        ),
        (
            assign(FRANCE, enemy, wigan),
            CommandRejection::FrontElsewhere,
        ),
        (
            assign(BRITAIN, army, Mission::Front(FrontId(9))),
            CommandRejection::UnknownFront,
        ),
        (
            assign(BRITAIN, army, Mission::SeaLane(CHANNEL)),
            CommandRejection::WrongMission,
        ),
        (
            assign(BRITAIN, fleet, Mission::SeaLane(ROAD)),
            CommandRejection::WrongMission,
        ),
        (
            assign(BRITAIN, fleet, Mission::SeaLane(LinkId(9))),
            CommandRejection::UnknownLink,
        ),
    ];
    for (command, reason) in wrong {
        assert_eq!(world.submit(command), Err(reason), "{command:?}");
    }
}

#[test]
fn losses_are_made_good_with_goods_and_men_from_where_the_army_is() {
    let cost = 8.0;
    let mut world = theater(|defs| {
        defs.components[ComponentId(5)].cost = vec![amount(COAL, cost)];
        defs.diplomacy.fronts.losses_per_day = 0.5;
        let rules = &mut defs.economy.population;
        rules.births_per_year = 0.0;
        rules.deaths_per_year = 0.0;
        rules.hunger_deaths_per_year = 0.0;
        rules.migration_per_month = 0.0;
    });
    let units = WorldCommand::OrderUnits {
        country: BRITAIN,
        building: building_of(&world, LONDON, COAL_MINE),
        design: DesignId(1),
        count: 4,
    };
    submit(&mut world, units);
    weeks(&mut world, 5);
    let army = FormationId(0);
    war_for(&mut world, &[Demand::Cession(WIGAN)]);
    let front = front_at(&world, WIGAN);
    order(&mut world, assign(BRITAIN, army, Mission::Front(front)));
    run(&mut world, 3);
    let rest = WorldCommand::SetMission {
        country: BRITAIN,
        formation: army,
        mission: None,
    };
    order(&mut world, rest);
    let people = |world: &World| world.state().pops.size.iter().sum::<f64>();
    let strength = |world: &World| world.state().forces.formations.strength[army];
    let (before, weak) = (people(&world), strength(&world));
    assert!(weak < 0.9, "{weak}");
    weeks(&mut world, 1);
    // At most 10% of an army a week.
    assert!(strength(&world) <= weak + 0.1 + 1e-9);
    weeks(&mut world, 20);
    assert_eq!(strength(&world), 1.0);
    // Every man who joined 4,000 soldiers left the people of London.
    let joined = (1.0 - weak) * 4000.0;
    assert!((before - people(&world) - joined).abs() < 1e-6);
}

#[test]
fn every_number_of_a_battle_is_explained_by_its_terms() {
    let (mut world, army, front) = attack_on_wigan(3, |defs| {
        defs.military.armies.supplies = vec![amount(COAL, 2.0)];
    });
    for _ in 0..5 {
        run(&mut world, 1);
        assert_explained(world.explain_power(army, None), |out| {
            world.explain_power(army, out)
        });
        for side in [0, 1] {
            let (attack, defense) = (
                world.explain_attack(front, side, None),
                world.explain_defense(front, side, None),
            );
            assert_explained(attack, |out| world.explain_attack(front, side, out));
            assert_explained(defense, |out| world.explain_defense(front, side, out));
        }
        let advance = world.explain_advance(front, None);
        assert!(advance > 0.0);
        assert_explained(advance, |out| world.explain_advance(front, out));
    }
}
