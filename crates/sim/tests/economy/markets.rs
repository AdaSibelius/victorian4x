//! Prices, rationing, and settlement.

use crate::setup::*;

#[test]
fn a_price_moves_halfway_to_the_target_set_by_the_shortage() {
    let mut world = world(staff_the_ironworks);
    weeks(&mut world, 1);
    let market = &world.state().nodes.market[WIGAN];
    // The mine offers 150 coal and the ironworks replaces the 44 it used:
    // 22 are the usual reserve (ADR-088), so 128 count, ratio (44 - 128) / 128,
    // target 10 * (1 + 0.75 * ratio) = 5.08, halfway from 10: 7.54.
    assert_close(market.supply[COAL], 150.0);
    assert_close(market.demand[COAL], 44.0);
    assert_close(market.price[COAL], 10.0 - 3.75 * 84.0 / 128.0);
    // Everyone wants grain and there is none: 20 -> halfway to 35.
    assert_close(market.price[GRAIN], 27.5);
    weeks(&mut world, 1);
    // 27.5 -> halfway to 35.
    assert_close(world.state().nodes.market[WIGAN].price[GRAIN], 31.25);
}

#[test]
fn buyers_and_sellers_settle_at_the_new_price() {
    let mut world = world(staff_the_ironworks);
    let before = world.state().buildings.cash.clone();
    // Reference wages: (3 grain + 0.5 coal) / 1000 / 0.2 = 0.325 for laborers, 0.2 for clerks.
    // Four weeks of running costs: 4 * 2000 * 0.325, and 4 * 2 * (130 + 4 + 200).
    assert_close(before[WIGAN_MINE], 2600.0);
    assert_close(before[WIGAN_IRONWORKS], 2672.0);
    weeks(&mut world, 1);
    let after = &world.state().buildings.cash;
    // 44 coal at the new 7.54 (see above), not at the old 10. Neither firm has cash above its reserve,
    // so no dividend is paid.
    let coal = 44.0 * (10.0 - 3.75 * 84.0 / 128.0);
    assert_close(after[WIGAN_MINE], 2600.0 + coal - 2000.0 * 0.325);
    assert_close(after[WIGAN_IRONWORKS], 2672.0 - coal - 268.0);
}

#[test]
fn wages_reach_the_workers_after_the_state_takes_its_tax() {
    let mut world = world(|defs| defs.scenario.buildings.truncate(1));
    let before = world.state().pops.wealth[WIGAN_LABORERS];
    weeks(&mut world, 1);
    let state = world.state();
    // 2,000 miners at 0.325, 10% income tax. There is no grain to spend it on.
    assert_close(state.pops.wealth[WIGAN_LABORERS] - before, 585.0);
    assert_close(
        state.countries.treasury[crate::common::BRITAIN],
        1_000_065.0,
    );
}

#[test]
fn luxuries_wait_until_industry_has_its_inputs() {
    // Laborers want coal as a luxury. Needing little grain, they can soon afford it. The
    // ironworks wants 44 coal a week as an input.
    let coal_bought_by_laborers = |mined_per_level: f64| {
        let mut world = world(|defs| {
            staff_the_ironworks(defs);
            defs.methods[HAND_MINING].outputs[0].amount = mined_per_level;
            defs.professions[LABORERS].basic_needs[0].amount = 0.1;
        });
        let mut bought = 0.0;
        for _ in 0..10 {
            weeks(&mut world, 1);
            bought += world.state().pops.luxury[WIGAN_LABORERS][0];
        }
        bought
    };
    // Four levels at 125% make 10 coal a week, then 150.
    let (scarce, plenty) = (coal_bought_by_laborers(2.0), coal_bought_by_laborers(30.0));
    assert!(scarce < 1e-9, "{scarce}");
    assert!(plenty > 0.1, "{plenty}");
}

#[test]
fn a_state_without_money_stops_hiring_and_buying() {
    // Smelting without a product is a public service.
    let run_with_treasury = |treasury: f64| {
        let mut world = world(|defs| {
            staff_the_ironworks(defs);
            defs.methods[SMELTING].outputs.clear();
            defs.scenario.countries[crate::common::BRITAIN].treasury = treasury;
        });
        weeks(&mut world, 1);
        let state = world.state();
        let staffing = state.buildings.last_run[WIGAN_IRONWORKS].map(|run| run.staffing);
        (staffing, state.countries.treasury[crate::common::BRITAIN])
    };
    assert_eq!(run_with_treasury(100_000.0).0, Some(1.0));
    // Half of the 268 that a full staff costs. Income taxes come in after the wages.
    let (staffing, treasury) = run_with_treasury(134.0);
    assert_close(staffing.expect("a week has passed"), 0.5);
    assert!(treasury >= 0.0, "{treasury}");
    assert_eq!(run_with_treasury(0.0).0, Some(0.0));
}
