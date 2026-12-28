//! Equipment, its wear, and method switches.

use defs::{IdVec, MethodDef, MethodId};
use sim::World;

use crate::common::run;
use crate::setup::*;

const NEW_METHOD: MethodId = MethodId(2);

/// Offer the ironworks a method that makes 20 iron per level instead of 10.
fn offer(defs: &mut defs::Defs, equipment: Vec<defs::Amount>) {
    let mut method: MethodDef = defs.methods[SMELTING].clone();
    method.key = "hot_blast_smelting".to_owned();
    method.outputs[0].amount = 20.0;
    method.equipment = equipment;
    defs.methods = defs
        .methods
        .iter()
        .cloned()
        .chain([method])
        .collect::<IdVec<_, _>>();
    defs.buildings[defs::BuildingTypeId(1)]
        .methods
        .push(NEW_METHOD);
}

#[test]
fn equipment_in_use_wears_two_percent_a_month_while_buffered_equipment_does_not() {
    // Both the installed and the new equipment include grain, which nobody sells. So the
    // installed grain is never replaced, and the switch never happens.
    let mut world = world(|defs| {
        staff_the_ironworks(defs);
        defs.methods[SMELTING].equipment = vec![amount(GRAIN, 5.0)];
        offer(defs, vec![amount(IRON, 8.0), amount(GRAIN, 1.0)]);
    });
    world
        .submit(set_method(WIGAN_IRONWORKS, NEW_METHOD))
        .expect("the method is offered and needs only puddling");
    // To 1 Feb, 1 Mar, 1 Apr, and 1 May 1836.
    let mut expected = 10.0;
    for (month, days) in [31, 29, 31, 30].into_iter().enumerate() {
        run(&mut world, days);
        expected *= 0.98;
        let buildings = &world.state().buildings;
        assert_close(buildings.equipment[WIGAN_IRONWORKS][GRAIN], expected);
        // Eight iron for each of two levels, complete within the first month.
        assert_close(buildings.buffer[WIGAN_IRONWORKS][IRON], 16.0);
        assert_eq!(
            buildings.pending[WIGAN_IRONWORKS],
            Some(NEW_METHOD),
            "{month}"
        );
    }
    // Worn equipment makes less: installed 10 * 0.98^4 of 10.
    weeks(&mut world, 1);
    let run = world.state().buildings.last_run[WIGAN_IRONWORKS].expect("it runs");
    assert_close(run.equipment_factor, 0.98_f64.powi(4));
}

#[test]
fn spares_from_the_market_replace_what_wore_out() {
    let mut world = world(staff_the_ironworks);
    // 1 Feb is day 31: 2% of 10 iron is gone, and the next market is on day 35.
    run(&mut world, 31);
    assert_close(
        world.state().buildings.equipment[WIGAN_IRONWORKS][IRON],
        9.8,
    );
    run(&mut world, 4);
    assert_close(
        world.state().buildings.equipment[WIGAN_IRONWORKS][IRON],
        10.0,
    );
    assert_close(world.state().nodes.market[WIGAN].sold[IRON], 0.2);
}

#[test]
fn a_method_switches_only_when_all_its_equipment_has_been_bought() {
    let mut world = world(|defs| {
        staff_the_ironworks(defs);
        offer(defs, vec![amount(IRON, 20.0)]);
    });
    world
        .submit(set_method(WIGAN_IRONWORKS, NEW_METHOD))
        .expect("the method is offered");
    weeks(&mut world, 1);
    // The market offers the 22 iron of the first week, and two levels need 40.
    let buildings = &world.state().buildings;
    assert_eq!(buildings.method[WIGAN_IRONWORKS], SMELTING);
    assert_close(buildings.buffer[WIGAN_IRONWORKS][IRON], 22.0);

    weeks(&mut world, 1);
    let buildings = &world.state().buildings;
    assert_close(buildings.equipment[WIGAN_IRONWORKS][IRON], 40.0);
    assert_close(buildings.buffer[WIGAN_IRONWORKS][IRON], 0.0);
    assert_eq!(buildings.method[WIGAN_IRONWORKS], NEW_METHOD);
    assert_eq!(buildings.pending[WIGAN_IRONWORKS], None);
    weeks(&mut world, 1);
    let run = world.state().buildings.last_run[WIGAN_IRONWORKS].expect("it runs");
    assert_eq!(run.method, NEW_METHOD);
}

#[test]
fn calling_off_a_switch_keeps_the_goods_as_spares() {
    let mut world = world(|defs| {
        staff_the_ironworks(defs);
        offer(defs, vec![amount(IRON, 8.0), amount(GRAIN, 1.0)]);
    });
    let submit = |world: &mut World, method| {
        let command = set_method(WIGAN_IRONWORKS, method);
        world.submit(command).expect("both methods are offered");
    };
    submit(&mut world, NEW_METHOD);
    run(&mut world, 28);
    assert_close(world.state().buildings.buffer[WIGAN_IRONWORKS][IRON], 16.0);
    submit(&mut world, SMELTING);
    run(&mut world, 7);
    // 1 Feb took 0.2 of the 10 installed iron. The market of day 35 delivered new spares
    // before leftovers were looked at, so all 16 are still there for later.
    let buildings = &world.state().buildings;
    assert_eq!(buildings.pending[WIGAN_IRONWORKS], None);
    let total =
        buildings.buffer[WIGAN_IRONWORKS][IRON] + buildings.equipment[WIGAN_IRONWORKS][IRON];
    assert_close(total, 26.0);
}
