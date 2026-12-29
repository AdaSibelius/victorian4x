//! Fleets, armies, and unit orders in saves, and what saves from before them gain.

use std::sync::Arc;

use defs::{
    BuildingId, BuildingTypeId, ComponentId, Control, Defs, DesignId, FormationId, GoodId, LinkDef,
    LinkModeId, NodeId, Part, Parts, StartBuilding, StartPop, WorldCommand,
};
use sim::World;

use crate::campaign::HOT_BLAST;
use crate::common::{fixture_defs, run, BRITAIN};

/// `arming_campaign()`, written when saves were at version 6. Never regenerate it.
const SAVE_V6: &[u8] = include_bytes!("../fixtures/save_v6.bin");
const SAVE_V5: &[u8] = include_bytes!("../fixtures/save_v5.bin");

const COAL: GoodId = GoodId(1);
const IRON: GoodId = GoodId(2);
const WIGAN: NodeId = NodeId(1);
const CAPE: NodeId = NodeId(3);
const MINE: BuildingId = BuildingId(0);
const IRONWORKS: BuildingId = BuildingId(1);
const STEAMER: DesignId = DesignId(0);
const ARMY: DesignId = DesignId(1);

fn design(parts: &[(u16, u16)]) -> WorldCommand {
    let parts: Vec<Part> = parts
        .iter()
        .map(|&(component, count)| Part {
            component: ComponentId(component),
            count,
        })
        .collect();
    WorldCommand::SaveDesign {
        country: BRITAIN,
        parts: Parts::new(&parts).expect("they are few"),
    }
}

fn order(building: BuildingId, design: DesignId, count: u16) -> WorldCommand {
    WorldCommand::OrderUnits {
        country: BRITAIN,
        building,
        design,
        count,
    }
}

/// Britain with clerks for the ironworks at Wigan, and with the Cape 5,000 km from there.
fn arming_defs() -> Arc<Defs> {
    let mut defs = (*fixture_defs()).clone();
    let scenario = &mut defs.scenario;
    scenario.countries[BRITAIN].techs.push(HOT_BLAST);
    scenario.nodes[CAPE].control = Control::Country(BRITAIN);
    scenario.pops.push(StartPop {
        node: WIGAN,
        profession: defs::ProfessionId(1),
        size: 1000,
        enslaved: false,
    });
    scenario.links.push(LinkDef {
        from: WIGAN,
        to: CAPE,
        mode: LinkModeId(1),
        distance_km: 5000.0,
        level: 1,
    });
    scenario.buildings.push(StartBuilding {
        node: CAPE,
        building: BuildingTypeId(0),
        method: defs::MethodId(0),
        level: 1,
    });
    Arc::new(defs)
}

/// 90 days in which a steamer and an army are finished, the steamer sails for the Cape, and two
/// more of each are ordered.
pub fn arming_campaign() -> World {
    let mut world = World::new(arming_defs(), 42);
    let steamer = [(0, 1), (1, 1), (2, 1), (3, 20), (4, 2)];
    for command in [design(&steamer), design(&[(5, 1)])] {
        assert_eq!(world.submit(command), Ok(()));
    }
    run(&mut world, 1);
    let orders = [
        order(IRONWORKS, STEAMER, 1),
        order(MINE, ARMY, 1),
        order(IRONWORKS, STEAMER, 2),
    ];
    for command in orders {
        assert_eq!(world.submit(command), Ok(()));
    }
    run(&mut world, 79);
    let formations = &world.state().forces.formations;
    let mut ids = formations.node.ids();
    let fleet = ids.find(|id| formations.design[*id] == STEAMER);
    let sail = WorldCommand::MoveFormation {
        country: BRITAIN,
        formation: fleet.expect("it is finished within 66 days"),
        node: CAPE,
    };
    assert_eq!(world.submit(sail), Ok(()));
    run(&mut world, 10);
    world
}

#[test]
fn a_version_6_save_loads_with_its_fleet_at_sea_and_its_yards_at_work() {
    let mut world = World::load(SAVE_V6).expect("version 6 saves stay readable");
    let forces = &world.state().forces;
    assert_eq!((world.state().days_elapsed, world.state().seed), (90, 42));
    let formations = &forces.formations;
    assert_eq!(*formations.design, [ARMY, STEAMER]);
    let (army, fleet) = (FormationId(0), FormationId(1));
    assert_eq!(formations.voyage[army], None);
    // It left on day 81, and 5,000 km take 13 days at 399 km a day.
    let voyage = formations.voyage[fleet].expect("it is under way");
    assert_eq!((voyage.to, voyage.arrives), (CAPE, 94));
    // 200 units in full bunkers on day 77, less 1.25 for each day in port and 12.5 at sea.
    assert!((formations.stores[fleet][COAL] - (200.0 - 3.0 * 1.25 - 10.0 * 12.5)).abs() < 1e-6);
    // Two steamers need 130 iron, and are built no faster than it arrives.
    let queue = &forces.yards[&IRONWORKS];
    assert_eq!(
        (queue.len(), queue[0].design, queue[0].count),
        (1, STEAMER, 2)
    );
    let share = queue[0].delivered[IRON] / 130.0;
    assert!(share > 0.0 && queue[0].work <= share * 2320.0 + 1e-6);

    run(&mut world, 5);
    let formations = &world.state().forces.formations;
    assert_eq!(formations.node[fleet], CAPE);
    assert_eq!(formations.voyage[fleet], None);
}

#[test]
fn a_version_5_save_gains_military_rules() {
    let mut world = World::load(SAVE_V5).expect("version 5 saves stay readable");
    let forces = &world.state().forces;
    assert!(forces.yards.is_empty() && forces.formations.node.is_empty());
    // The built-in rules, less what this small world has no goods and buildings for.
    let military = &world.defs().military;
    assert_eq!(military.ships.endurance_days, 90.0);
    assert_eq!(military.ships.fuel, Some(COAL));
    assert!(military.yards.is_empty());
    let army = design(&[(5, 1)]);
    assert_eq!(world.submit(army), Ok(()));
    run(&mut world, 1);
    assert_eq!(world.state().forces.designs.country.len(), 1);
    let refused = Err(sim::CommandRejection::NotAYard);
    assert_eq!(world.submit(order(MINE, DesignId(0), 1)), refused);
}
