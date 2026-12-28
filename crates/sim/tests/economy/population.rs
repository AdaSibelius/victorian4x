//! Wages, births and deaths, and migration.

use defs::{Control, CountryId, PopId};
use sim::World;

use crate::common::{run, BRITAIN};
use crate::setup::*;

const LONDON_CLERKS: PopId = PopId(0);

#[test]
fn a_surplus_of_workers_lowers_the_wage() {
    let mut world = world(|_| {});
    // To 1 Feb. The fifth market is on day 35, so last week is that of day 28.
    run(&mut world, 31);
    let pops = &world.state().pops;
    // Paris: jobs J for 18,000 workers. One tenth of the way to 0.325 * (1 + 0.5 * scarcity).
    let scarcity = (pops.jobs[PARIS_LABORERS] - 18_000.0) / 18_000.0;
    assert!(scarcity < -0.9, "{scarcity}");
    assert_close(
        pops.wage[PARIS_LABORERS],
        0.325 * (1.0 + 0.1 * 0.5 * scarcity),
    );
}

#[test]
fn a_shortage_of_workers_raises_the_wage() {
    let mut world = world(|defs| defs.scenario.pops[2].size = 1250);
    run(&mut world, 31);
    let pops = &world.state().pops;
    assert!(pops.jobs[PARIS_LABORERS] > 250.0);
    assert!(pops.wage[PARIS_LABORERS] > 0.325);
}

#[test]
fn a_pop_without_food_shrinks_and_a_fed_one_grows() {
    let mut hungry = world(|_| {});
    run(&mut hungry, 31);
    // 3.5% births, 2.2% deaths, and all of the 3% hunger deaths a year, for one month.
    let expected = 90_000.0 * (1.0 + (0.035 - 0.022 - 0.03) / 12.0);
    assert_close(hungry.state().pops.size[PARIS_LABORERS], expected);

    // Miners that dig up grain. Paris needs 3 per 1,000: 3 of the 30 made each week.
    let mut fed = world(|defs| {
        defs.methods[HAND_MINING].outputs = vec![amount(GRAIN, 30.0)];
        defs.scenario.pops[2].size = 1000;
    });
    run(&mut fed, 31);
    assert_close(fed.state().pops.basic[PARIS_LABORERS][0], 1.0);
    let expected = 1000.0 * (1.0 + (0.035 - 0.022) / 12.0);
    assert_close(fed.state().pops.size[PARIS_LABORERS], expected);
}

/// To 1 March, without births and deaths. By then Wigan's miners have bought coal with their
/// wages, while London, one road away, has nothing.
fn two_months_with_wigan_in(country: CountryId) -> World {
    let mut world = world(|defs| {
        let rules = &mut defs.economy.population;
        rules.births_per_year = 0.0;
        rules.deaths_per_year = 0.0;
        rules.hunger_deaths_per_year = 0.0;
        rules.savings_weeks = 0.5;
        defs.scenario.nodes[WIGAN].control = Control::Country(country);
    });
    run(&mut world, 60);
    assert!(world.explain_standard_of_living(WIGAN_LABORERS, None) > 0.0);
    world
}

#[test]
fn people_move_to_a_better_life_and_take_their_money() {
    let world = two_months_with_wigan_in(BRITAIN);
    let state = world.state();
    let settlers = PopId(4);
    assert_eq!(state.pops.node[settlers], WIGAN);
    assert_eq!(state.pops.profession[settlers], CLERKS);
    let moved = state.pops.size[settlers];
    assert!(moved > 0.0);
    assert!(state.pops.wealth[settlers] > 0.0);
    assert_close(state.pops.size[LONDON_CLERKS] + moved, 40_000.0);
    // London has no work for laborers.
    assert_eq!(state.pops.size[WIGAN_LABORERS], 25_000.0);
}

#[test]
fn nobody_moves_across_a_border() {
    let world = two_months_with_wigan_in(CountryId(1));
    let sizes = [40_000.0, 25_000.0, 90_000.0, 3_000.0];
    assert_eq!(*world.state().pops.size, sizes);
}
