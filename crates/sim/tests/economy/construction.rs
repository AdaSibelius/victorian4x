//! Building new levels from delivered goods.

use defs::{BuildingId, BuildingTypeId};
use sim::Posting;

use crate::common::{run, BRITAIN};
use crate::setup::*;

#[test]
fn construction_stands_still_without_its_materials() {
    // Without the ironworks nobody sells iron.
    let mut world = world(|defs| {
        defs.scenario.buildings.remove(1);
    });
    world
        .submit(build(WIGAN, COAL_MINE))
        .expect("Britain owns Wigan");
    run(&mut world, 400);
    let state = world.state();
    assert_eq!(state.buildings.level[WIGAN_MINE], 4);
    let project = &state.nodes.projects[WIGAN][0];
    assert_eq!(project.days_worked, 0);
    assert_eq!(state.nodes.market[WIGAN].demand[IRON], 10.0);
    let spent = state.countries.ledger[BRITAIN].posted[Posting::ConstructionMaterials as usize];
    assert_eq!(spent, 0.0);
}

#[test]
fn work_never_runs_ahead_of_the_delivered_materials() {
    // 2.2 iron a week for a level that needs 10: the site waits for every delivery.
    let mut world = world(|defs| {
        staff_the_ironworks(defs);
        defs.methods[SMELTING].outputs[0].amount = 1.0;
        defs.buildings[COAL_MINE].construction_days = 20;
    });
    world
        .submit(build(WIGAN, COAL_MINE))
        .expect("Britain owns Wigan");
    let mut waited = 0;
    let mut previous = 0;
    for _ in 0..200 {
        world.tick_day();
        let state = world.state();
        let Some(project) = state.nodes.projects[WIGAN].first() else {
            break;
        };
        let supplied = project.delivered[IRON] / 10.0;
        assert!(f64::from(project.days_worked) <= supplied * 20.0 + 1e-6);
        waited += u32::from(project.days_worked == previous);
        previous = project.days_worked;
    }
    assert_eq!(world.state().buildings.level[WIGAN_MINE], 5);
    assert!(waited > 10, "work stopped for only {waited} days");
}

#[test]
fn an_expansion_opens_after_its_days_of_work_and_starts_with_cash() {
    let mut world = world(staff_the_ironworks);
    world
        .submit(build(WIGAN, COAL_MINE))
        .expect("Britain owns Wigan");
    // The first market on day 7 delivers 10 of the 22 iron made. Work starts on day 8 and
    // takes 90 days, so the level opens on day 97.
    run(&mut world, 7);
    let state = world.state();
    let paid = state.countries.ledger[BRITAIN].posted[Posting::ConstructionMaterials as usize];
    assert_close(paid, -10.0 * state.nodes.market[WIGAN].price[IRON]);
    run(&mut world, 89);
    assert_eq!(world.state().buildings.level[WIGAN_MINE], 4);
    let cash = world.state().buildings.cash[WIGAN_MINE];
    run(&mut world, 1);
    let state = world.state();
    assert_eq!(state.buildings.level[WIGAN_MINE], 5);
    assert!(state.nodes.projects[WIGAN].is_empty());
    // Four weeks of 500 miners' wages, from the treasury.
    let capital = 4.0 * 500.0 * state.pops.wage[WIGAN_LABORERS];
    assert_close(state.buildings.cash[WIGAN_MINE] - cash, capital);
    let granted = state.countries.ledger[BRITAIN].posted[Posting::StartupCapital as usize];
    assert_close(granted, -capital);
}

#[test]
fn a_queue_supplies_one_project_at_a_time_and_new_buildings_open_equipped() {
    let ironworks = BuildingTypeId(1);
    let mut world = world(|defs| {
        staff_the_ironworks(defs);
        // A third building type: another ironworks, not yet standing at Wigan.
        let mut foundry = defs.buildings[ironworks].clone();
        foundry.key = "foundry".to_owned();
        defs.buildings = defs.buildings.iter().cloned().chain([foundry]).collect();
    });
    let foundry = BuildingTypeId(2);
    for building in [COAL_MINE, foundry] {
        world
            .submit(build(WIGAN, building))
            .expect("Britain owns Wigan");
    }
    run(&mut world, 96);
    let queue = &world.state().nodes.projects[WIGAN];
    assert_eq!(queue.len(), 2);
    assert!(queue[1].delivered.iter().all(|amount| *amount == 0.0));

    let mut days = 96;
    while world.state().buildings.node.len() == 3 {
        world.tick_day();
        days += 1;
        assert!(days < 600, "the foundry never opened");
    }
    let state = world.state();
    let opened = BuildingId(3);
    assert_eq!(state.buildings.building_type[opened], foundry);
    assert_eq!(state.buildings.level[opened], 1);
    // coke_smelting needs 5 iron of equipment per level, less one month's wear at most.
    let installed = state.buildings.equipment[opened][IRON];
    assert!((4.9..=5.0).contains(&installed), "{installed}");
    assert!(state.buildings.cash[opened] > 0.0);
}
