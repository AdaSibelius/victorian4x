//! Small worlds with one thing changed, and names for what is in them.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use defs::{
    load_defs, Amount, BuildingId, BuildingTypeId, Defs, GoodId, LinkId, LinkModeId, MethodId,
    NodeId, PopId, ProfessionId, StartBuilding, StartPop, WorldCommand,
};
use sim::World;

use crate::common::{fixture_defs, run, BRITAIN};

// Positions in crates/defs/tests/fixtures/valid.
pub const GRAIN: GoodId = GoodId(0);
pub const COAL: GoodId = GoodId(1);
pub const IRON: GoodId = GoodId(2);
pub const LONDON: NodeId = NodeId(0);
pub const WIGAN: NodeId = NodeId(1);
pub const ROAD: LinkId = LinkId(0);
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

/// The fixture campaign after `change`. Sellers keep no reserve, so every store starts empty and the
/// first market has just what was made that week, as most of these tests calculate.
pub fn world(change: impl FnOnce(&mut Defs)) -> World {
    let mut defs = (*fixture_defs()).clone();
    defs.economy.freight.stock_weeks = 1.0;
    change(&mut defs);
    World::new(Arc::new(defs), 42)
}

/// The fixture has no clerks at Wigan, so its ironworks stands idle without this.
pub fn staff_the_ironworks(defs: &mut Defs) {
    defs.scenario.pops.push(StartPop {
        node: WIGAN,
        profession: CLERKS,
        size: 1000,
        enslaved: false,
    });
}

/// An ironworks at Wigan that looks for many more clerks than live there, for others to become.
pub fn look_for_clerks(defs: &mut Defs) {
    staff_the_ironworks(defs);
    let clerks = defs.scenario.pops.last_mut().expect("it was just added");
    clerks.size = 50;
    defs.scenario.buildings.push(StartBuilding {
        node: WIGAN,
        building: BuildingTypeId(1),
        method: SMELTING,
        level: 8,
    });
    defs.livelihoods.retraining.share_per_month = 0.5;
    // Owners do not take in anyone, and clerks are the owners of the fixture.
    defs.economy.population.owners.clear();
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

/// One mine at Wigan and 40,000 clerks in London who need 40 coal a week and have savings for
/// years. Nobody at Wigan wants any. Bringing a unit of coal down the road between them takes
/// 11 days and costs `freight` pounds.
///
/// The first week leaves 150 coal at Wigan at 10 -> 6.25 (halfway to 2.5) and an empty market in
/// London at 10 -> 13.75 (halfway to 17.5): a spread of 7.5.
pub fn coal_for_london(freight: f64, change: impl FnOnce(&mut Defs)) -> World {
    world(|defs| {
        defs.scenario.buildings.truncate(1);
        defs.professions[LABORERS].luxury_needs.clear();
        defs.professions[CLERKS].basic_needs = vec![amount(COAL, 1.0)];
        defs.economy.population.savings_weeks = 500.0;
        // Coal weighs 2 tons per unit, and the road is 320 km long.
        defs.link_modes[LinkModeId(0)].cost_per_ton_km = freight / 2.0 / 320.0;
        change(defs);
    })
}

/// The real scenario of `data/`, in which nobody acts on their own.
pub fn scenario_defs() -> Defs {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/north_atlantic");
    let mut defs = load_defs(&dir).expect("data/ is valid");
    defs.ai.enabled = false;
    defs.budget.automation.at_start = false;
    defs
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
            enslaved: false,
        })
        .collect();
    defs
}
