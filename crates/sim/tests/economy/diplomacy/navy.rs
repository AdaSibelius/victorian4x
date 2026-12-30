//! Fleets on sea lanes: control, blockades, and landings.

use defs::Cause;

use super::*;

/// Power of a ship when it is ready: ten guns of 2, and 10% more for each of 4 points of armor.
const POWER: f64 = 20.0 * 1.4;
/// What closes the 450 km between London and Paris.
const NEEDED: f64 = 45.0;

fn patrol(world: &mut World, country: CountryId, fleet: FormationId) {
    order(world, assign(country, fleet, Mission::SeaLane(CHANNEL)));
}

/// Fleets of so many ships for Britain and France, ready, on the sea lane between their capitals.
fn fleets(ships: [u16; 2], change: impl FnOnce(&mut Defs)) -> (World, Vec<FormationId>) {
    let mut world = theater(change);
    let mut fleets = Vec::new();
    for (country, count) in [BRITAIN, FRANCE].into_iter().zip(ships) {
        if count > 0 {
            let fleet = raise(&mut world, country, SHIP, count);
            patrol(&mut world, country, fleet);
            fleets.push(fleet);
        }
    }
    run(&mut world, 100);
    (world, fleets)
}

#[test]
fn a_blockade_closes_a_sea_lane_as_far_as_the_fleet_outweighs_the_enemy() {
    let capacity = |world: &World| world.explain_link_capacity(CHANNEL, None);
    let (mut world, _) = fleets([1, 0], |_| {});
    let full = capacity(&world);
    assert!(full > 0.0);
    // In peace, a patrol stops nobody.
    assert_eq!(world.explain_blockade(CHANNEL, None), 0.0);
    war_for(&mut world, &[Demand::Reparations]);
    let closed = world.explain_blockade(CHANNEL, None);
    assert!((closed - POWER / NEEDED).abs() < 1e-3, "{closed}");
    assert_close(capacity(&world), full * (1.0 - closed));

    let (mut even, _) = fleets([1, 1], |_| {});
    war_for(&mut even, &[Demand::Reparations]);
    assert!(even.explain_blockade(CHANNEL, None) < 1e-6);

    let (mut strong, _) = fleets([3, 1], |_| {});
    war_for(&mut strong, &[Demand::Reparations]);
    assert_eq!(strong.explain_blockade(CHANNEL, None), 1.0);
    assert_eq!(capacity(&strong), 0.0);
    for side in [0, 1] {
        let control = strong.explain_sea_control(WAR, side, CHANNEL, None);
        assert_eq!(control, [1.0, 0.0][side]);
        assert_explained(control, |out| {
            strong.explain_sea_control(WAR, side, CHANNEL, out)
        });
    }
    assert_explained(1.0, |out| strong.explain_blockade(CHANNEL, out));
}

#[test]
fn the_weaker_fleet_loses_faster_and_a_blockade_ends_with_the_war() {
    let (mut world, fleets) = fleets([3, 1], |_| {});
    war_for(&mut world, &[Demand::Reparations]);
    run(&mut world, 30);
    let strength = &world.state().forces.formations.strength;
    let [strong, weak] = [fleets[0], fleets[1]].map(|fleet| strength[fleet]);
    // It faces 3 of 4 parts of all guns there, at 1% a day.
    assert!((weak - 0.9925_f64.powi(31)).abs() < 0.01, "{weak}");
    assert!(weak < strong && strong < 1.0, "{strong}");
    assert_eq!(world.state().links.open[CHANNEL], 0.0);

    let country = FRANCE;
    order(&mut world, WorldCommand::Concede { country, war: WAR });
    assert!(world.state().links.open.iter().all(|open| *open == 1.0));
}

#[test]
fn a_lost_battle_and_a_closed_sea_count_for_the_other_side() {
    // Britain starts the war, so what it wins counts above 0.
    for (ships, sign) in [([3, 1], 1.0), ([1, 3], -1.0)] {
        let (mut world, _) = fleets(ships, |_| {});
        war_for(&mut world, &[Demand::Reparations]);
        run(&mut world, 30);
        let mut terms = Vec::new();
        world.explain_war_score(WAR, Some(&mut terms));
        let of = |cause| {
            let term = terms.iter().find(|term| term.cause == cause);
            sign * term.expect("it counts").amount
        };
        // On the first of 31 days the smaller fleet loses 0.75% of all its country has, and the
        // larger one 0.25%. Losing everything costs 50 points.
        let (mut large, mut small, mut battles) = (3.0, 1.0, 0.0);
        for _ in 0..31 {
            let lost = [small, large].map(|enemy| 0.01 * enemy / (large + small));
            battles += 50.0 * (lost[1] - lost[0]);
            large *= 1.0 - lost[0];
            small *= 1.0 - lost[1];
        }
        assert!((of(Cause::Battles) - battles).abs() < 0.01, "{terms:?}");
        // All lanes of France are closed, or one of two of Britain, at 0.1 points a day.
        let stopped = if sign > 0.0 { 3.1 } else { 1.55 };
        assert!(
            (of(Cause::TradeStopped) - stopped).abs() < 0.11,
            "{terms:?}"
        );
    }
}

#[test]
fn losses_count_against_all_forces_of_a_side_and_not_only_those_in_the_battle() {
    let (mut world, _) = fleets([3, 1], |_| {});
    // France fights for Prussia, which has no forces, and keeps 10,000 soldiers at home.
    raise(&mut world, FRANCE, ARMY, 10);
    run(&mut world, 100);
    sign(&mut world, PRUSSIA, FRANCE, Pact::Defense);
    let play = WorldCommand::StartPlay {
        country: BRITAIN,
        target: PRUSSIA,
        demands: demands(&[Demand::Reparations]),
    };
    order(&mut world, play);
    order(&mut world, join(FRANCE, PRUSSIA, None));
    let declare = WorldCommand::DeclareWar {
        country: BRITAIN,
        war: WAR,
    };
    order(&mut world, declare);
    let sides = &world.state().diplomacy.wars[WAR].sides;
    assert_eq!(sides[1].members, [PRUSSIA, FRANCE]);
    // A day at 1%, against three times and a third of the own power.
    let army = 10.0;
    let lost = [0.0025, 0.0075 * POWER / (POWER + army)];
    for (side, lost) in sides.iter().zip(lost) {
        assert!((side.losses - lost).abs() < 1e-5, "{} {lost}", side.losses);
    }
}

#[test]
fn a_blockade_also_stops_neutral_ships_to_the_enemy_but_not_to_others() {
    let mut world = theater(|defs| {
        for (from, to) in [(PARIS, CAPE), (LONDON, CAPE)] {
            defs.scenario.links.push(LinkDef {
                from,
                to,
                mode: LinkModeId(1),
                distance_km: 100.0,
                level: 1,
            });
        }
    });
    let (to_enemy, to_us) = (LinkId(3), LinkId(4));
    let ships = [to_enemy, to_us].map(|lane| {
        let fleet = raise(&mut world, BRITAIN, SHIP, 2);
        order(&mut world, assign(BRITAIN, fleet, Mission::SeaLane(lane)));
        fleet
    });
    assert_eq!(ships.len(), 2);
    war_for(&mut world, &[Demand::Reparations]);
    assert_eq!(world.state().links.open[to_enemy], 0.0);
    assert_eq!(world.state().links.open[to_us], 1.0);
}

#[test]
fn armies_land_only_where_their_own_fleet_controls_the_sea() {
    let landing = |ships: u16| {
        let mut world = theater(|_| {});
        let army = raise(&mut world, BRITAIN, ARMY, 40);
        if ships > 0 {
            let fleet = raise(&mut world, BRITAIN, SHIP, ships);
            patrol(&mut world, BRITAIN, fleet);
        }
        run(&mut world, 100);
        war_for(&mut world, &[Demand::Reparations]);
        let front = front_at(&world, PARIS);
        order(&mut world, assign(BRITAIN, army, Mission::Front(front)));
        let attack = world.explain_attack(front, 0, None);
        run(&mut world, 60);
        (attack, world.state().holder(PARIS))
    };
    assert_eq!(landing(0), (0.0, Some(FRANCE)));
    let (attack, holder) = landing(2);
    // Half of their power, as they come from ships.
    assert!((attack - 20.0).abs() < 0.1, "{attack}");
    assert_eq!(holder, Some(BRITAIN));
}

#[test]
fn patrols_burn_more_coal_than_ships_at_anchor() {
    let (mut world, fleets) = fleets([1, 0], |defs| defs.military.ships.fuel = Some(COAL));
    let burn = |world: &World| world.explain_upkeep(fleets[0], COAL, None);
    let on_patrol = burn(&world);
    let rest = WorldCommand::SetMission {
        country: BRITAIN,
        formation: fleets[0],
        mission: None,
    };
    order(&mut world, rest);
    // Half of full steam, against 10% in port.
    assert_close(on_patrol, 5.0 * burn(&world));
    assert!(on_patrol > 0.0);
}
