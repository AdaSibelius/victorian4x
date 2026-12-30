//! Conflicts before they come to war: who counts, who takes sides, and what both demand.

use defs::{Interrupt, PopId};
use sim::{CommandRejection, Side};

use super::*;

pub(super) const CEDE_WIGAN: Demand = Demand::Cession(WIGAN);
pub(super) const CAPE_PORT: Demand = Demand::TreatyPort(CAPE);

pub(super) fn play(country: CountryId, target: CountryId, list: &[Demand]) -> WorldCommand {
    WorldCommand::StartPlay {
        country,
        target,
        demands: demands(list),
    }
}

/// Britain has demanded Wigan of France.
pub(super) fn crisis(change: impl FnOnce(&mut Defs)) -> World {
    let mut world = theater(change);
    order(&mut world, play(BRITAIN, FRANCE, &[CEDE_WIGAN]));
    world
}

pub(super) fn add(country: CountryId, demand: Demand) -> WorldCommand {
    WorldCommand::AddDemand {
        country,
        war: WAR,
        demand,
    }
}

pub(super) fn side(world: &World, side: usize) -> &Side {
    &world.state().diplomacy.wars[WAR].sides[side]
}

pub(super) fn is_over(world: &World) -> bool {
    world.state().diplomacy.wars[WAR].phase == WarPhase::Over
}

pub(super) fn pays(world: &World, from: CountryId, to: CountryId) -> bool {
    let mut treaties = world.state().diplomacy.in_force();
    treaties.any(|(_, t)| t.terms == TreatyTerms::Reparations && t.countries == [to, from])
}

#[test]
fn an_ally_who_stays_away_loses_the_pact_and_a_part_of_its_good_name() {
    let refuse = WorldCommand::RefuseCall {
        country: PRUSSIA,
        war: WAR,
    };
    // Turning the call down does the same as not answering until the war begins.
    for answers in [true, false] {
        let mut world = theater(|_| {});
        let pact = sign(&mut world, FRANCE, PRUSSIA, Pact::Defense);
        order(&mut world, play(BRITAIN, FRANCE, &[CEDE_WIGAN]));
        let friendly = world.explain_relations(FRANCE, PRUSSIA, None);
        if answers {
            order(&mut world, refuse);
        }
        let country = BRITAIN;
        order(&mut world, WorldCommand::DeclareWar { country, war: WAR });
        assert_eq!(side(&world, 1).members, [FRANCE]);
        assert!(side(&world, 1).called.is_empty());
        assert!(!world.state().diplomacy.treaties[pact].is_in_force());
        // The pact was worth 20 points, and breaking it costs 15.
        let hurt = world.explain_relations(FRANCE, PRUSSIA, None);
        assert_close(hurt, friendly - 35.0);
    }
}

#[test]
fn a_great_power_joins_either_side_with_one_demand_and_others_need_a_call() {
    for (with, demand, at) in [
        (BRITAIN, Demand::Reparations, 0),
        (FRANCE, Demand::TreatyPort(LONDON), 1),
    ] {
        let mut world = crisis(|_| {});
        order(&mut world, join(PRUSSIA, with, Some(demand)));
        assert_eq!(side(&world, at).members, [with, PRUSSIA]);
        let claim = side(&world, at).claims.last().expect("it made one");
        assert_eq!((claim.by, claim.demand), (PRUSSIA, demand));
        let again = world.submit(add(PRUSSIA, Demand::TreatyPort(PARIS)));
        assert_eq!(again, Err(CommandRejection::NoRoom));
    }
    // With a single great power in the world, which Prussia is not without any forces.
    let mut world = theater(|defs| defs.diplomacy.crises.great_powers = 1);
    raise(&mut world, BRITAIN, ARMY, 10);
    order(&mut world, play(BRITAIN, FRANCE, &[CEDE_WIGAN]));
    let outsider = world.submit(join(PRUSSIA, FRANCE, None));
    assert_eq!(outsider, Err(CommandRejection::NoGreatPower));
}

#[test]
fn nobody_joins_against_a_friend_or_once_the_war_has_begun() {
    let mut world = theater(|_| {});
    sign(&mut world, BRITAIN, PRUSSIA, Pact::Defense);
    order(&mut world, play(BRITAIN, FRANCE, &[CEDE_WIGAN]));
    let against = world.submit(join(PRUSSIA, FRANCE, None));
    assert_eq!(against, Err(CommandRejection::BoundByTreaty));
    let country = BRITAIN;
    order(&mut world, WorldCommand::DeclareWar { country, war: WAR });
    let late = world.submit(join(PRUSSIA, BRITAIN, None));
    assert_eq!(late, Err(CommandRejection::AtWarAlready));
}

#[test]
fn a_side_demands_four_things_at_most_and_nothing_twice() {
    let mut world = crisis(|_| {});
    let twice = world.submit(add(BRITAIN, Demand::TreatyPort(WIGAN)));
    assert_eq!(twice, Err(CommandRejection::DemandedTwice));
    for demand in [Demand::Reparations, Demand::TreatyPort(PARIS)] {
        order(&mut world, add(BRITAIN, demand));
    }
    assert_eq!(side(&world, 0).claims.len(), 3);
    order(&mut world, join(PRUSSIA, FRANCE, Some(Demand::Reparations)));
    order(&mut world, add(FRANCE, Demand::TreatyPort(LONDON)));
    assert_eq!(side(&world, 1).claims.len(), 2);
    let twice = world.submit(add(FRANCE, Demand::Reparations));
    assert_eq!(twice, Err(CommandRejection::DemandedTwice));
}

#[test]
fn forces_count_for_less_the_farther_they_are_and_overseas_only_with_ships() {
    let mut world = theater(|defs| {
        defs.diplomacy.crises.soldiers_per_ship = 1000.0;
        defs.diplomacy.crises.days_for_half = 9.0;
        defs.diplomacy.crises.fleets_on_land = 0.0;
        // 450 km at 150 km a day: three days from London to Paris.
        let sea = defs.scenario.links[CHANNEL].mode;
        defs.link_modes[sea].km_per_day = 150.0;
    });
    let army = raise(&mut world, BRITAIN, ARMY, 10);
    let demand = Demand::TreatyPort(PARIS);
    order(&mut world, play(BRITAIN, FRANCE, &[demand]));
    let power = |world: &World| world.explain_power_at(WAR, BRITAIN, None);
    assert_close(power(&world), 0.0);
    raise(&mut world, BRITAIN, SHIP, 4);
    let full = world.explain_power(army, None);
    // Three days off, where nine would halve it, with ships for four of the ten armies.
    let expected = full * 9.0 / 12.0 * 0.4;
    assert!(
        (power(&world) - expected).abs() < 1e-6,
        "{} {expected}",
        power(&world)
    );
    let explain = |out: Option<&mut Vec<_>>| world.explain_power_at(WAR, BRITAIN, out);
    assert_explained(expected, explain);
}

#[test]
fn what_a_crisis_asks_of_the_player_stops_the_clock() {
    let mut world = theater(|defs| {
        defs.ai.enabled = true;
        defs.scenario.player = Some(PRUSSIA);
        defs.ai.crises.talks_after_days = 1000;
    });
    sign(&mut world, FRANCE, PRUSSIA, Pact::Defense);
    submit(&mut world, play(BRITAIN, FRANCE, &[CEDE_WIGAN]));
    let called = Interrupt::CalledToArms {
        war: WAR,
        ally: PRUSSIA,
    };
    assert!(called.is_urgent());
    assert_eq!(world.tick_day(), Some(called));
}

#[test]
fn a_great_power_has_a_part_of_the_armies_fleets_and_wages_of_the_world() {
    let mut world = theater(|defs| defs.diplomacy.crises.great_powers = 2);
    let armies =
        [(BRITAIN, 6), (FRANCE, 2)].map(|(country, count)| raise(&mut world, country, ARMY, count));
    raise(&mut world, FRANCE, SHIP, 1);
    weeks(&mut world, 1);
    let pops = &world.state().pops;
    let wages = |country| {
        let ours = |pop: &PopId| world.state().nodes.owner[pops.node[*pop]] == Some(country);
        let ours = pops.node.ids().filter(ours);
        ours.map(|pop| pops.employed[pop] * pops.wage[pop])
            .sum::<f64>()
    };
    let all = wages(BRITAIN) + wages(FRANCE) + wages(PRUSSIA);
    assert!(all > 0.0);
    let [ours, theirs] = armies.map(|army| world.explain_power(army, None));
    let share = ours / (ours + theirs);
    let standing = |country| world.explain_standing(country, None);
    let expected = 25.0 * share + 50.0 * wages(BRITAIN) / all;
    assert!((standing(BRITAIN) - expected).abs() < 1e-6, "{expected}");
    let expected = 25.0 * (1.0 - share) + 25.0 + 50.0 * wages(FRANCE) / all;
    assert!((standing(FRANCE) - expected).abs() < 1e-6, "{expected}");
    let ranked = if standing(BRITAIN) > standing(FRANCE) {
        [BRITAIN, FRANCE]
    } else {
        [FRANCE, BRITAIN]
    };
    assert_eq!(world.great_powers(), ranked);
}

#[test]
fn before_the_first_market_day_the_jobs_of_a_country_stand_for_its_wages() {
    let defs = theater(|_| {}).defs().clone();
    let mut world = World::new(defs, 42);
    let standing = |world: &World| {
        [BRITAIN, FRANCE, PRUSSIA].map(|country| world.explain_standing(country, None))
    };
    let someone_works = |world: &World| world.state().pops.employed.iter().any(|n| *n > 0.0);
    assert!(!someone_works(&world));
    let first = standing(&world);
    weeks(&mut world, 1);
    assert!(someone_works(&world));
    // All 50 points for wages, and none for forces, since there are none.
    assert!((first.iter().sum::<f64>() - 50.0).abs() < 1e-9, "{first:?}");
    for (first, after) in first.into_iter().zip(standing(&world)) {
        assert!((first - after).abs() < 3.0, "{first} to {after}");
    }
}
