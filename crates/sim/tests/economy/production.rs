//! ADR-006: `level * base_output * throughput * staffing * input_fill * equipment_factor`.

use defs::{Cause, NodeId};

use crate::setup::*;

/// Shares multiplying the base output of a building's last run.
fn factors(
    world: &sim::World,
    building: defs::BuildingId,
    good: defs::GoodId,
) -> Vec<(Cause, f64)> {
    let mut terms = Vec::new();
    world.explain_output(building, good, Some(&mut terms));
    terms
        .iter()
        .filter_map(|term| term.factor.map(|factor| (term.cause, factor)))
        .collect()
}

fn factor(world: &sim::World, building: defs::BuildingId, good: defs::GoodId, cause: Cause) -> f64 {
    let all = factors(world, building, good);
    let found = all.iter().find(|(c, _)| *c == cause);
    found
        .unwrap_or_else(|| panic!("{cause:?} is not in {all:?}"))
        .1
}

#[test]
fn a_supplied_building_makes_its_level_times_base_output_times_throughput() {
    let mut world = world(staff_the_ironworks);
    weeks(&mut world, 1);
    // One level makes 30 coal. Four levels add 3 * 10% throughput, capped at 25%.
    assert_close(world.explain_output(PARIS_MINE, COAL, None), 30.0);
    assert_close(
        world.explain_output(WIGAN_MINE, COAL, None),
        4.0 * 30.0 * 1.25,
    );
    // Two levels of 10 iron at 110%.
    assert_close(world.explain_output(WIGAN_IRONWORKS, IRON, None), 22.0);
    // 20 coal * 2 levels * 110%: used from the store of two weeks, then bought back.
    assert_close(world.state().buildings.inputs[WIGAN_IRONWORKS][COAL], 88.0);
}

#[test]
fn output_follows_the_scarcest_profession() {
    // 1,250 people are 250 workers for the 500 jobs of the mine.
    let mut half = world(|defs| defs.scenario.pops[2].size = 1250);
    weeks(&mut half, 1);
    assert_close(half.explain_output(PARIS_MINE, COAL, None), 15.0);
    assert_close(half.state().pops.employed[PARIS_LABORERS], 250.0);

    let mut no_clerks = world(|_| {});
    weeks(&mut no_clerks, 1);
    assert_close(no_clerks.explain_output(WIGAN_IRONWORKS, IRON, None), 0.0);
}

#[test]
fn a_building_that_runs_out_of_inputs_makes_less_and_then_lays_off_staff() {
    // Only the ironworks, with 1.25 weeks of coal and nobody selling more.
    let mut world = world(|defs| {
        staff_the_ironworks(defs);
        defs.scenario.buildings.remove(0);
        defs.economy.industry.input_weeks = 1.25;
    });
    let ironworks = defs::BuildingId(0);
    weeks(&mut world, 1);
    assert_close(world.explain_output(ironworks, IRON, None), 22.0);
    weeks(&mut world, 1);
    // A quarter week of coal is left. Staff goes halfway from 1 to 0.25, and those 0.625
    // could use 2.5 times as much coal as there is.
    assert_close(factor(&world, ironworks, IRON, Cause::Staffing), 0.625);
    assert_close(factor(&world, ironworks, IRON, Cause::InputFill), 0.4);
    assert_close(world.explain_output(ironworks, IRON, None), 22.0 * 0.25);
    assert_close(world.state().buildings.inputs[ironworks][COAL], 0.0);
}

#[test]
fn unsold_goods_stay_in_store_until_the_building_stops_making_more() {
    // Nobody in Paris can afford coal: its laborers start with savings only.
    let mut world = world(|defs| defs.professions[LABORERS].luxury_needs.clear());
    weeks(&mut world, 1);
    assert_close(world.state().buildings.outputs[PARIS_MINE][COAL], 30.0);
    weeks(&mut world, 60);
    let stored = world.state().buildings.outputs[PARIS_MINE][COAL];
    // Room for 4 weeks of 30. Hiring lags, so it may overshoot by less than another week.
    assert!((90.0..150.0).contains(&stored), "{stored}");
    let staffing = factor(&world, PARIS_MINE, COAL, Cause::Staffing);
    assert!(staffing < 0.05, "{staffing}");
}

#[test]
fn a_new_year_brings_each_node_another_harvest_within_the_spread() {
    let mut seen = Vec::new();
    for seed in 0..20 {
        let mut world = sim::World::new(std::sync::Arc::new(scenario_defs()), seed);
        crate::common::run(&mut world, 365);
        assert!(world.state().nodes.harvest.iter().all(|h| *h == 1.0));
        crate::common::run(&mut world, 1);
        for harvest in world.state().nodes.harvest.iter() {
            assert!((0.8..=1.2).contains(harvest), "seed {seed}: {harvest}");
            assert!(!seen.contains(harvest), "seed {seed} repeats {harvest}");
            seen.push(*harvest);
        }
    }
}

#[test]
fn the_harvest_scales_crops_and_nothing_else() {
    let mut defs = scenario_defs();
    // Nobody adds a farm.
    defs.livelihoods.owners.projects = 0;
    let mut world = sim::World::new(std::sync::Arc::new(defs), 42);
    crate::common::run(&mut world, 366 + 7);
    let (state, defs) = (world.state(), world.defs());
    let mut crops = 0;
    for building in state.buildings.node.ids() {
        let node: NodeId = state.buildings.node[building];
        for output in &defs.methods[state.buildings.method[building]].outputs {
            let harvest = factors(&world, building, output.good)
                .into_iter()
                .find(|(cause, _)| *cause == Cause::Harvest);
            let is_crop = ["grain", "raw_cotton"].contains(&defs.goods[output.good].key.as_str());
            let expected = is_crop.then_some((Cause::Harvest, state.nodes.harvest[node]));
            assert_eq!(harvest, expected);
            crops += u32::from(is_crop);
        }
    }
    // Six grain farms and one cotton plantation in scenario.ron.
    assert_eq!(crops, 7);
}
