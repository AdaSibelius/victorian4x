//! Orders at shipyards and arsenals: materials, work, and what comes out.

use defs::{Cause, Posting, ProjectId};
use sim::CommandRejection;

use super::*;

#[test]
fn a_ship_takes_its_materials_from_the_market_and_its_days_of_work() {
    let mut world = armed_world(|_| ());
    submit(&mut world, order(WIGAN_IRONWORKS, STEAMER, 1));
    run(&mut world, 6);
    // The market of day 7 sells 22 iron, and the ship needs 65.
    let state = world.state();
    let market = &state.nodes.market[WIGAN];
    let placed = &state.forces.yards[&WIGAN_IRONWORKS][0];
    assert_close(placed.delivered[IRON], 22.0);
    assert_eq!(placed.work, 0.0);
    let ledger = &state.countries.ledger[BRITAIN];
    let paid = ledger.posted[Posting::ConstructionMaterials as usize];
    assert_close(paid, -22.0 * market.price[IRON]);
    let id = placed.id;
    assert_close(world.explain_materials(id, None), 22.0 / 65.0);

    // 2 levels at 10 tons, 10% more for their size: 22 tons a day, less what wear takes.
    run(&mut world, 1);
    let work = world.explain_yard_work(WIGAN_IRONWORKS, None);
    assert_close(work, 22.0);
    assert_close(world.explain_progress(id, None), 22.0 / 1160.0);

    let days = 8 + until_commissioned(&mut world);
    // 1,160 tons take 52.7 days, starting on day 8.
    assert!((60..=66).contains(&days), "{days}");
    let forces = &world.state().forces;
    assert!(forces.yards[&WIGAN_IRONWORKS].is_empty());
    let formations = &forces.formations;
    assert_eq!(formations.country[FIRST], BRITAIN);
    assert_eq!(formations.design[FIRST], STEAMER);
    assert_eq!(formations.node[FIRST], WIGAN);
    assert_eq!(formations.count[FIRST], 1);
    assert_eq!(world.explain_progress(id, None), 0.0);
}

#[test]
fn work_never_runs_ahead_of_the_materials() {
    // 2.2 iron a week, so that 65 take most of a year.
    let mut world = armed_world(|defs| defs.methods[SMELTING].outputs[0].amount = 1.0);
    submit(&mut world, order(WIGAN_IRONWORKS, STEAMER, 1));
    let mut waited = 0;
    let mut previous = 0.0;
    for _ in 0..150 {
        world.tick_day();
        let order = &world.state().forces.yards[&WIGAN_IRONWORKS][0];
        assert!(order.work <= order.delivered[IRON] / 65.0 * 1160.0 + 1e-6);
        waited += u32::from(order.work == previous);
        previous = order.work;
    }
    assert!(previous > 0.0 && waited > 50, "waited {waited} days");
}

#[test]
fn an_order_for_several_ships_forms_one_fleet_and_costs_as_much_as_all_of_them() {
    let mut world = armed_world(|_| ());
    submit(&mut world, order(WIGAN_IRONWORKS, STEAMER, 3));
    let mut bought = 0.0_f64;
    while world.state().forces.formations.node.is_empty() {
        let yards = &world.state().forces.yards;
        let first = yards.get(&WIGAN_IRONWORKS).and_then(|queue| queue.first());
        bought = first.map_or(bought, |order| order.delivered[IRON]);
        assert!(world.state().days_elapsed < 1000);
        world.tick_day();
    }
    assert_close(bought, 3.0 * 65.0);
    assert_eq!(world.state().forces.formations.count[FIRST], 3);
    assert_eq!(world.state().forces.formations.node.len(), 1);
}

#[test]
fn a_shipyard_without_a_product_works_as_well_as_it_is_staffed_and_supplied() {
    let mut world = armed_world(|defs| defs.methods[SMELTING].outputs.clear());
    assert_eq!(world.explain_yard_work(WIGAN_IRONWORKS, None), 0.0);
    // Coal comes from next door, but there is no iron to replace worn equipment.
    weeks(&mut world, 15);
    let run = world.state().buildings.last_run[WIGAN_IRONWORKS].expect("it ran");
    let mut terms = Vec::new();
    let work = world.explain_yard_work(WIGAN_IRONWORKS, Some(&mut terms));
    let parts = run.staffing * run.input_fill * run.equipment_factor;
    assert!(parts < 1.0, "its equipment has worn");
    assert_close(work, 22.0 * parts);
    assert!(terms.iter().any(|term| term.cause == Cause::Staffing));
}

#[test]
fn worn_equipment_slows_a_yard_that_also_sells() {
    let mut world = armed_world(|defs| defs.economy.industry.wear_per_month = 0.5);
    let mut worst = 1.0_f64;
    for _ in 0..12 {
        weeks(&mut world, 1);
        let run = world.state().buildings.last_run[WIGAN_IRONWORKS].expect("it ran");
        let work = world.explain_yard_work(WIGAN_IRONWORKS, None);
        assert_close(work, 22.0 * run.equipment_factor);
        worst = worst.min(run.equipment_factor);
    }
    assert!(worst < 0.9, "{worst}");
}

#[test]
fn an_arsenal_that_cannot_sell_its_product_still_equips_armies() {
    // Nobody wants coal once the pops have no use for it, so the mine lays off its miners.
    let mut world = armed_world(|defs| {
        defs.professions[LABORERS].luxury_needs.clear();
        defs.scenario.buildings.remove(1);
        defs.components[INFANTRY].cost = Vec::new();
    });
    weeks(&mut world, 20);
    let staffing = world.state().buildings.last_run[WIGAN_MINE].map(|run| run.staffing);
    assert!(staffing.is_some_and(|share| share < 0.2), "{staffing:?}");
    submit(&mut world, order(WIGAN_MINE, ARMY, 1));
    // 4 levels at 20 soldiers, and 25% more for their size, equip 1,000 in ten days.
    assert_eq!(until_commissioned(&mut world), 10);
}

#[test]
fn orders_can_be_moved_and_cancelled_like_projects() {
    let mut world = armed_world(|_| ());
    for count in [1, 2, 3] {
        submit(&mut world, order(WIGAN_IRONWORKS, STEAMER, count));
    }
    run(&mut world, 10);
    let counts = |world: &World| {
        let queue = &world.state().forces.yards[&WIGAN_IRONWORKS];
        queue.iter().map(|order| order.count).collect::<Vec<_>>()
    };
    let queue = &world.state().forces.yards[&WIGAN_IRONWORKS];
    let ids: Vec<ProjectId> = queue.iter().map(|order| order.id).collect();
    assert!(queue[1].delivered.iter().all(|amount| *amount == 0.0));
    let work = queue[0].work;
    assert!(work > 0.0);
    let country = BRITAIN;
    let to_the_end = WorldCommand::MoveProject {
        country,
        project: ids[0],
        place: 9,
    };
    submit(&mut world, to_the_end);
    run(&mut world, 1);
    assert_eq!(counts(&world), [2, 3, 1]);
    assert_eq!(world.state().forces.yards[&WIGAN_IRONWORKS][2].work, work);
    let cancel = |project| WorldCommand::CancelProject { country, project };
    submit(&mut world, cancel(ids[1]));
    run(&mut world, 1);
    assert_eq!(counts(&world), [3, 1]);
    let gone = Err(CommandRejection::UnknownProject);
    assert_eq!(world.submit(cancel(ids[1])), gone);
}

#[test]
fn orders_that_no_yard_can_fill_are_refused() {
    let mut world = armed_world(|defs| {
        // An ironworks in London, where no ship can call.
        defs.scenario.buildings.push(StartBuilding {
            node: LONDON,
            building: IRONWORKS,
            method: SMELTING,
            level: 1,
        });
        defs.military.yards.truncate(1);
    });
    let london = BuildingId(4);
    let before = world.state_hash();
    let cases = [
        (order(BuildingId(9), STEAMER, 1), "UnknownBuilding"),
        (order(PARIS_MINE, ARMY, 1), "NotInControl"),
        (order(WIGAN_IRONWORKS, DesignId(2), 1), "UnknownDesign"),
        (order(WIGAN_MINE, ARMY, 1), "NotAYard"),
        (order(WIGAN_IRONWORKS, ARMY, 1), "OtherYard"),
        (order(london, STEAMER, 1), "NoPort"),
        (order(WIGAN_IRONWORKS, STEAMER, 0), "NothingOrdered"),
    ];
    for (command, expected) in cases {
        let refused = world.submit(command).expect_err(expected);
        assert_eq!(format!("{refused:?}"), expected);
    }
    assert_eq!(world.state_hash(), before);
}
