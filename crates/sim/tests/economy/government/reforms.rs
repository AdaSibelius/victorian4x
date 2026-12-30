//! How serfdom and slavery end in countries that nobody plays (ADR-059), and what they decide about
//! companies (ADR-069).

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
fn a_rival_ends_bondage_at_new_year_once_those_against_it_outweigh_those_for_it() {
    let mut world = bondage(-1.0, true);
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
