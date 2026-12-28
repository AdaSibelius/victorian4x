//! Ships and armies: how they are designed, built, moved, and supplied.

mod design;
mod movement;
mod supply;
mod yards;

use defs::Defs;

use crate::state::State;

pub(crate) use design::check as check_parts;
pub use design::{explain_design, DesignFlaw};
pub(crate) use movement::{explain_range, order_move, plan_move};
pub(crate) use supply::{
    explain_readiness, explain_stores, explain_upkeep, missing_stores, supplied_at,
};
pub(crate) use yards::{
    can_build, cancel, explain_materials, explain_progress, explain_work, missing_materials,
    order as order_units, reorder,
};

/// Whoever arrives today is in port today. Units that are finished today need nothing before
/// tomorrow.
pub(crate) fn daily(state: &mut State, defs: &Defs) {
    movement::arrive(state);
    supply::consume(state, defs);
    yards::work(state, defs);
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

    /// The iron of an army at Wigan and of the next army on order there, after two months in
    /// which Wigan belongs to `owner`.
    fn iron_at_wigan(owner: CountryId) -> [f64; 2] {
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
        let army = forces.formations.stores[FormationId(0)][iron];
        [army, forces.yards[&building][0].delivered[iron]]
    }

    #[test]
    fn a_conqueror_neither_supplies_enemy_armies_nor_builds_more_of_them() {
        assert!(iron_at_wigan(CountryId(0)).iter().all(|iron| *iron > 0.0));
        assert_eq!(iron_at_wigan(CountryId(1)), [0.0, 0.0]);
    }
}
