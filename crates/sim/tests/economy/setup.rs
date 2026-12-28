//! Small worlds with one thing changed, and names for what is in them.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use defs::{
    load_defs, Amount, BuildingId, BuildingTypeId, Defs, GoodId, MethodId, NodeId, PopId,
    ProfessionId, StartBuilding, StartPop, WorldCommand,
};
use sim::World;

use crate::common::{fixture_defs, run, BRITAIN};

// Positions in crates/defs/tests/fixtures/valid.
pub const GRAIN: GoodId = GoodId(0);
pub const COAL: GoodId = GoodId(1);
pub const IRON: GoodId = GoodId(2);
pub const WIGAN: NodeId = NodeId(1);
pub const HAND_MINING: MethodId = MethodId(0);
pub const SMELTING: MethodId = MethodId(1);
pub const COAL_MINE: BuildingTypeId = BuildingTypeId(0);
pub const LABORERS: ProfessionId = ProfessionId(0);
pub const CLERKS: ProfessionId = ProfessionId(1);
pub const WIGAN_MINE: BuildingId = BuildingId(0);
pub const WIGAN_IRONWORKS: BuildingId = BuildingId(1);
pub const PARIS_MINE: BuildingId = BuildingId(2);
pub const WIGAN_LABORERS: PopId = PopId(1);
pub const PARIS_LABORERS: PopId = PopId(2);

/// The fixture campaign after `change`.
pub fn world(change: impl FnOnce(&mut Defs)) -> World {
    let mut defs = (*fixture_defs()).clone();
    change(&mut defs);
    World::new(Arc::new(defs), 42)
}

/// The fixture has no clerks at Wigan, so its ironworks stands idle without this.
pub fn staff_the_ironworks(defs: &mut Defs) {
    defs.scenario.pops.push(StartPop {
        node: WIGAN,
        profession: CLERKS,
        size: 1000,
    });
}

pub fn amount(good: GoodId, amount: f64) -> Amount {
    Amount { good, amount }
}

pub fn build(node: NodeId, building: BuildingTypeId) -> WorldCommand {
    WorldCommand::Build {
        country: BRITAIN,
        node,
        building,
    }
}

pub fn set_method(building: BuildingId, method: MethodId) -> WorldCommand {
    WorldCommand::SetMethod {
        country: BRITAIN,
        building,
        method,
    }
}

pub fn weeks(world: &mut World, count: u32) {
    run(world, count * 7);
}

pub fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-6,
        "{actual} is not {expected}"
    );
}

/// The real scenario of `data/`.
pub fn scenario_defs() -> Defs {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    load_defs(&dir).expect("data/ is valid")
}

/// The real scenario with everyone and everything at its first node. All goods meet their
/// buyers there, so every chain of production runs, which it cannot while nodes are cut off
/// from each other.
pub fn one_market_defs() -> Defs {
    let mut defs = scenario_defs();
    let mut levels = BTreeMap::new();
    for start in &defs.scenario.buildings {
        *levels.entry((start.building, start.method)).or_insert(0) += start.level;
    }
    let mut sizes = BTreeMap::new();
    for start in &defs.scenario.pops {
        *sizes.entry(start.profession).or_insert(0) += start.size;
    }
    let node = NodeId(0);
    defs.scenario.buildings = levels
        .into_iter()
        .map(|((building, method), level)| StartBuilding {
            node,
            building,
            method,
            level,
        })
        .collect();
    defs.scenario.pops = sizes
        .into_iter()
        .map(|(profession, size)| StartPop {
            node,
            profession,
            size,
        })
        .collect();
    defs
}
