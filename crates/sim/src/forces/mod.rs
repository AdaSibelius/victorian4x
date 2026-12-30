//! Ships and armies: how they are designed, built, moved, and supplied.

mod design;
mod movement;
mod power;
mod recovery;
mod supply;
mod yards;

use defs::{Arm, Defs, DesignId, FormationId};

use crate::state::State;

pub use design::explain_design;
pub(crate) use movement::{explain_range, order_move, plan_move, plan_patrol, Ways};
pub(crate) use power::{
    explain_national_power, explain_power, lose_strength, national_power, ship_power, soldiers,
};
pub(crate) use recovery::missing as missing_refit;
pub(crate) use supply::{
    explain_readiness, explain_stores, explain_upkeep, full_stores, missing_stores, supplied_at,
};
pub(crate) use yards::{
    can_build, cancel, explain_materials, explain_progress, explain_work, missing_materials,
    order as order_units, reorder,
};

/// Whoever arrives today is in port today. Units that are finished today need nothing before
/// tomorrow.
pub(crate) fn daily(state: &mut State, defs: &Defs) {
    movement::arrive(state);
    movement::withdraw(state, defs);
    recovery::refit(state, defs);
    supply::consume(state, defs);
    yards::work(state, defs);
}

pub(crate) fn arm_of(state: &State, defs: &Defs, formation: FormationId) -> Arm {
    arm_of_design(state, defs, state.forces.formations.design[formation])
}

pub(crate) fn arm_of_design(state: &State, defs: &Defs, design: DesignId) -> Arm {
    state.forces.designs.parts[design]
        .check(&defs.components)
        .expect("I2: only sound designs are saved")
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use defs::{
        Amount, BuildingId, ComponentId, CountryId, DesignId, FormationId, GoodId, NodeId, Part,
        Parts, WorldCommand,
    };

    use crate::World;

    /// Whether an army of Britain is still at Wigan, and the iron of the next army on order there,
    /// after two months in which Wigan belongs to `owner`.
    fn two_months_at_wigan(owner: CountryId) -> (bool, f64) {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../defs/tests/fixtures/valid");
        let mut defs = defs::load_defs(&data).expect("the fixture is valid");
        let mut clerks = defs.scenario.pops[0].clone();
        clerks.node = NodeId(1);
        // The ironworks needs clerks.
        defs.scenario.pops.push(clerks);
        let (country, building, iron) = (CountryId(0), BuildingId(0), GoodId(2));
        let (component, count) = (ComponentId(5), 1);
        let amount = 0.1;
        defs.components[component].cost = vec![Amount { good: iron, amount }];
        let mut world = World::new(Arc::new(defs), 42);
        let parts = Parts::new(&[Part { component, count }]).expect("one part");
        let save = WorldCommand::SaveDesign { country, parts };
        assert_eq!(world.submit(save), Ok(()));
        world.tick_day();
        for count in [1, 1000] {
            let order = WorldCommand::OrderUnits {
                country,
                building,
                design: DesignId(0),
                count,
            };
            assert_eq!(world.submit(order), Ok(()));
        }
        while world.state.forces.formations.node.is_empty() {
            world.tick_day();
        }
        world.state.nodes.owner[NodeId(1)] = Some(owner);
        for _ in 0..60 {
            world.tick_day();
        }
        let forces = &world.state.forces;
        let stayed = forces.formations.node[FormationId(0)] == NodeId(1);
        (stayed, forces.yards[&building][0].delivered[iron])
    }

    #[test]
    fn a_conqueror_neither_keeps_enemy_armies_nor_builds_more_of_them() {
        let (stayed, iron) = two_months_at_wigan(CountryId(0));
        assert!(stayed && iron > 0.0, "{stayed} {iron}");
        assert_eq!(two_months_at_wigan(CountryId(1)), (false, 0.0));
    }
}
