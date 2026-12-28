//! Ships and armies, observed through a running world: design, building, supply, and movement.

mod designs;
mod gate;
mod movement;
mod supply;
mod yards;

use defs::{
    BuildingId, BuildingTypeId, ComponentId, Control, Defs, DesignId, FormationId, LinkDef,
    LinkModeId, NodeId, Part, Parts, StartBuilding, TechId, WorldCommand,
};
use sim::World;

use crate::common::{run, BRITAIN};
use crate::setup::*;

const CAPE: NodeId = NodeId(3);
const HOT_BLAST: TechId = TechId(0);

// Positions in components.ron of the fixture.
const HULL: ComponentId = ComponentId(0);
const ENGINE: ComponentId = ComponentId(1);
const BELT: ComponentId = ComponentId(2);
const GUN: ComponentId = ComponentId(3);
const BUNKER: ComponentId = ComponentId(4);
const INFANTRY: ComponentId = ComponentId(5);
const BATTERY: ComponentId = ComponentId(6);

/// In military.ron of the fixture, ironworks build ships and mines equip armies.
const IRONWORKS: BuildingTypeId = BuildingTypeId(1);
const STEAMER: DesignId = DesignId(0);
const ARMY: DesignId = DesignId(1);
const FIRST: FormationId = FormationId(0);

fn parts(list: &[(ComponentId, u16)]) -> Parts {
    let list: Vec<Part> = list
        .iter()
        .map(|&(component, count)| Part { component, count })
        .collect();
    Parts::new(&list).expect("few enough parts")
}

/// 710 of 900 tons in the hull: 150 of engine, 80 of armor, 60 of guns, and 420 of bunkers.
fn steamer() -> Parts {
    parts(&[(HULL, 1), (ENGINE, 1), (BELT, 1), (GUN, 20), (BUNKER, 2)])
}

fn army() -> Parts {
    parts(&[(INFANTRY, 1)])
}

fn save(parts: Parts) -> WorldCommand {
    WorldCommand::SaveDesign {
        country: BRITAIN,
        parts,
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

fn send(formation: FormationId, node: NodeId) -> WorldCommand {
    WorldCommand::MoveFormation {
        country: BRITAIN,
        formation,
        node,
    }
}

fn submit(world: &mut World, command: WorldCommand) {
    assert_eq!(world.submit(command), Ok(()), "{command:?}");
}

/// Britain can build steamers at Wigan, whose ironworks runs. A sea lane of 5,000 km leads from
/// there to the Cape, which is British and has a port, too. The designs are saved.
fn armed_world(change: impl FnOnce(&mut Defs)) -> World {
    let mut world = world(|defs| {
        staff_the_ironworks(defs);
        defs.scenario.countries[BRITAIN].techs.push(HOT_BLAST);
        defs.scenario.nodes[CAPE].control = Control::Country(BRITAIN);
        defs.scenario.links.push(LinkDef {
            from: WIGAN,
            to: CAPE,
            mode: LinkModeId(1),
            distance_km: 5000.0,
            level: 1,
        });
        defs.scenario.buildings.push(StartBuilding {
            node: CAPE,
            building: COAL_MINE,
            method: HAND_MINING,
            level: 1,
        });
        change(defs);
    });
    submit(&mut world, save(steamer()));
    submit(&mut world, save(army()));
    run(&mut world, 1);
    world
}

/// Tick until the next fleet or army is finished.
fn until_commissioned(world: &mut World) -> u32 {
    let before = world.state().forces.formations.node.len();
    for day in 1..=1000 {
        world.tick_day();
        if world.state().forces.formations.node.len() > before {
            return day;
        }
    }
    panic!("nothing was finished in 1,000 days");
}
