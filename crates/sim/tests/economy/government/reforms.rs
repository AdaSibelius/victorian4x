//! How serfdom and slavery end in countries that nobody plays (ADR-059, ADR-091), and what they
//! decide about companies (ADR-069).

use std::sync::Arc;

use defs::StartPop;

use super::*;
use crate::common::run;
use crate::setup::{world, LABORERS};

const PARIS: NodeId = NodeId(2);

/// France with serfdom and slavery, and what workingmen, its only group, make of both. Rivals wake
/// up when `enabled`.
fn bondage(approval: f64, enabled: bool) -> World {
    world(|defs| {
        defs.ai.enabled = enabled;
        defs.scenario.countries[FRANCE].laws = vec![SERFDOM, SLAVERY];
        defs.scenario.pops.push(StartPop {
            node: PARIS,
            profession: LABORERS,
            size: 1000,
            enslaved: true,
        });
        for law in [SERFDOM, SLAVERY] {
            defs.governance.laws[law].stances[0].approval = approval;
        }
        // Workingmen would rather own their land than rent it.
        let mut stance = defs.governance.laws[SERFDOM].stances[0].clone();
        stance.approval = 1.0;
        defs.governance.laws[OWN_LAND].stances = vec![stance];
    })
}

fn in_force(world: &World) -> [LawId; 2] {
    let laws = world.state().countries.laws[FRANCE];
    [laws.land, laws.labor]
}

#[test]
fn a_rival_ends_bondage_at_new_year_if_those_against_it_outweigh_those_for_it_by_enough() {
    // 2% for each of 50 points: certain.
    let mut world = bondage(-50.0, true);
    // To 31 December 1836, a leap year.
    run(&mut world, 365);
    assert_eq!(in_force(&world), [SERFDOM, SLAVERY]);
    run(&mut world, 2);
    assert_eq!(in_force(&world), [OWN_LAND, FREE_LABOR]);
    run(&mut world, 7);
    let pops = &world.state().pops;
    let mut held = pops.node.ids().filter(|pop| pops.enslaved[*pop]);
    assert!(held.all(|pop| pops.size[pop] == 0.0));
}

#[test]
fn how_soon_bondage_ends_is_up_to_the_seed_and_to_how_much_it_is_hated() {
    let ended = |approval: f64| {
        let ended = (0..40).map(|seed| {
            let defs = Arc::clone(bondage(approval, true).defs());
            let mut world = World::new(defs, seed);
            run(&mut world, 367);
            let [land, labor] = in_force(&world);
            usize::from(land != SERFDOM) + usize::from(labor != SLAVERY)
        });
        ended.sum::<usize>()
    };
    // Of 80 laws, 2% for each of 25 points end half at the first New Year, 40 with a standard
    // deviation of 4.5, and 2% for each of 5 points a tenth, 8 with one of 2.7.
    let (hated, disliked) = (ended(-25.0), ended(-5.0));
    assert!((27..=53).contains(&hated), "{hated}");
    assert!((1..=16).contains(&disliked), "{disliked}");
}

#[test]
fn the_rules_of_rivals_say_how_likely_the_end_of_bondage_is() {
    for (per_point, expected) in [(0.0, [SERFDOM, SLAVERY]), (0.04, [OWN_LAND, FREE_LABOR])] {
        let mut defs = (**bondage(-25.0, true).defs()).clone();
        defs.ai.reforms.abolition_per_point = per_point;
        // 4% for each of 25 points: certain.
        let mut world = World::new(Arc::new(defs), 42);
        run(&mut world, 367);
        assert_eq!(in_force(&world), expected, "{per_point} a point");
    }
}

#[test]
fn a_rival_keeps_bondage_that_those_with_a_say_want() {
    let mut world = bondage(1.0, true);
    run(&mut world, 3 * 366);
    assert_eq!(in_force(&world), [SERFDOM, SLAVERY]);
}

#[test]
fn nobody_reforms_a_country_for_its_player() {
    let mut world = world(|defs| {
        defs.ai.enabled = true;
        defs.scenario.countries[BRITAIN].laws = vec![SERFDOM, SLAVERY];
    });
    run(&mut world, 3 * 366);
    let laws = world.state().countries.laws[BRITAIN];
    assert_eq!([laws.land, laws.labor], [SERFDOM, SLAVERY]);
}

#[test]
fn a_rival_takes_the_law_on_companies_with_the_most_behind_it_at_new_year() {
    // Nobody has an opinion on partnerships, the law at the start.
    for (approval, expected) in [(2.0, HALF_STATE), (-2.0, PARTNERS)] {
        let mut world = world(|defs| {
            defs.ai.enabled = true;
            defs.governance.laws[HALF_STATE].stances[0].approval = approval;
        });
        let law = |world: &World| world.state().countries.laws[FRANCE].business;
        run(&mut world, 365);
        assert_eq!(law(&world), PARTNERS);
        run(&mut world, 2);
        assert_eq!(law(&world), expected, "workingmen: {approval}");
    }
}
