//! F9 Designs & Forces UI, typed flaws, yard orders, MoveFormation guard, and top-bar Readiness.

use defs::{
    BuildingId, Command, ComponentId, CountryId, DesignId, FormationId, Measure, NodeId, Part,
    Parts, WorldCommand,
};
use sim::World;

use super::{watched, Window, CAMPAIGN, CHANNEL_1836, QUIET_1836};
use crate::shell::{Screen, ShellState};

const BRITAIN: CountryId = CountryId(0);

fn component(key: &str) -> ComponentId {
    CHANNEL_1836
        .components
        .ids()
        .find(|id| CHANNEL_1836.components[*id].key == key)
        .unwrap_or_else(|| panic!("component {key} exists"))
}

pub(super) fn building_at(world: &World, node_key: &str, building_key: &str) -> BuildingId {
    let (state, defs) = (world.state(), world.defs());
    state
        .buildings
        .node
        .ids()
        .find(|id| {
            defs.scenario.nodes[state.buildings.node[*id]].key == node_key
                && defs.buildings[state.buildings.building_type[*id]].key == building_key
        })
        .unwrap_or_else(|| panic!("{building_key} at {node_key}"))
}

pub(super) fn sailing_frigate() -> Parts {
    Parts::new(&[
        Part {
            component: component("wooden_frigate_hull"),
            count: 1,
        },
        Part {
            component: component("full_sail_rig"),
            count: 1,
        },
        Part {
            component: component("long_32_pounder"),
            count: 6,
        },
    ])
    .expect("valid frigate parts")
}

#[test]
fn f9_designer_shows_typed_flaws_live_stats_inspector_and_saves_design() {
    let shell = ShellState {
        docked: Some(Screen::Forces),
        ..ShellState::default()
    };
    let mut window = Window::new(CAMPAIGN.clone(), shell);

    // Empty draft shows NoParts flaw.
    let drawn = window.settled();
    assert!(drawn.shows("Component Designer"));
    assert!(drawn.shows("Add at least one component to the design."));

    // Hull alone shows NoEngine flaw.
    let defs = window.defs.clone();
    window
        .shell
        .designer
        .set_count(&defs, component("wooden_frigate_hull"), 1);
    assert!(window
        .settled()
        .shows("A ship class needs an engine or sail rig."));

    // Coal engine without bunker shows NoBunker flaw.
    window
        .shell
        .designer
        .set_count(&defs, component("side_lever_engine"), 1);
    assert!(window
        .settled()
        .shows("A coal-burning engine needs a coal bunker."));

    // Adding a bunker makes it valid; live stats open Inspector on click.
    window
        .shell
        .designer
        .set_count(&defs, component("small_coal_bunker"), 1);
    let drawn = window.settled();
    assert!(!drawn.shows("A coal-burning engine needs a coal bunker."));
    assert!(drawn.shows("Disp (t)"));

    // Clicking Save Design emits WorldCommand::SaveDesign with the draft parts.
    let expected_parts = window.shell.designer.to_parts();
    let sent = window.click("Save Design");
    assert_eq!(
        sent,
        [Command::World(WorldCommand::SaveDesign {
            country: BRITAIN,
            parts: expected_parts,
        })]
    );

    // Clicking a draft stat opens its live derivation in Inspector.
    window.shell.select(crate::selection::Subject::DraftStat(
        expected_parts,
        defs::DesignStat::Displacement,
    ));
    let drawn = window.settled();
    assert!(drawn.shows("Total"));
    assert!(drawn.shows("Wooden Frigate Hull"));
}

#[test]
fn f9_queues_design_at_london_and_liverpool_and_manages_yard_orders() {
    let mut world = World::new(CHANNEL_1836.clone(), 42);
    world
        .submit(WorldCommand::SaveDesign {
            country: BRITAIN,
            parts: sailing_frigate(),
        })
        .unwrap();
    world.tick_day();
    let london_yard = building_at(&world, "london", "shipyard");
    let liverpool_yard = building_at(&world, "liverpool", "shipyard");

    // Queue one order at London and verify OrderUnits from F9 targets selected yard.
    let snap = watched(world.clone(), 1);
    let mut shell = ShellState {
        docked: Some(Screen::Forces),
        ..ShellState::default()
    };
    shell.designer.order_design = Some(DesignId(0));
    shell.designer.order_yard = Some(london_yard);
    shell.designer.order_count = 1;
    let mut window = Window::new(snap, shell);
    let sent = window.click("Order Units");
    assert_eq!(
        sent,
        [Command::World(WorldCommand::OrderUnits {
            country: BRITAIN,
            building: london_yard,
            design: DesignId(0),
            count: 1,
        })]
    );

    // Switch yard to Liverpool and order there too.
    window.shell.designer.order_yard = Some(liverpool_yard);
    let sent = window.click("Order Units");
    assert_eq!(
        sent,
        [Command::World(WorldCommand::OrderUnits {
            country: BRITAIN,
            building: liverpool_yard,
            design: DesignId(0),
            count: 1,
        })]
    );

    // Submit two orders to London shipyard and verify CancelProject / MoveProject controls.
    for _ in 0..2 {
        world
            .submit(WorldCommand::OrderUnits {
                country: BRITAIN,
                building: london_yard,
                design: DesignId(0),
                count: 1,
            })
            .unwrap();
    }
    let snap = watched(world, 7);
    let mut window = Window::new(
        snap,
        ShellState {
            docked: Some(Screen::Forces),
            ..ShellState::default()
        },
    );
    let drawn = window.settled();
    assert!(drawn.shows("Building"));
    assert!(drawn.shows("Queued (#2)"));
    let second_id = window.snapshot.yard_orders[1].id;
    let mut up_btns: Vec<_> = drawn
        .texts
        .iter()
        .filter(|t| t.text == "⏶")
        .map(|t| t.center)
        .collect();
    up_btns.sort_by(|a, b| a.y.total_cmp(&b.y));
    assert_eq!(
        up_btns.len(),
        2,
        "both yard rows show a move-earlier button"
    );
    let sent = window.click_at(up_btns[1]);
    assert_eq!(
        sent,
        [Command::World(WorldCommand::MoveProject {
            country: BRITAIN,
            project: second_id,
            place: 0,
        })]
    );
}

#[test]
fn top_bar_readiness_and_f9_formations_guard_duplicate_same_day_move() {
    let mut world = World::new(QUIET_1836.clone(), 42);
    world
        .submit(WorldCommand::SaveDesign {
            country: BRITAIN,
            parts: sailing_frigate(),
        })
        .unwrap();
    world.tick_day();
    let liverpool_yard = building_at(&world, "liverpool", "shipyard");
    world
        .submit(WorldCommand::OrderUnits {
            country: BRITAIN,
            building: liverpool_yard,
            design: DesignId(0),
            count: 1,
        })
        .unwrap();
    while world.state().forces.formations.node.is_empty() {
        world.tick_day();
    }
    let snap = watched(world, 14);
    let fleet = FormationId(0);
    assert!(snap
        .figures
        .contains_key(&Measure::NationalReadiness(BRITAIN)));

    let shell = ShellState {
        docked: Some(Screen::Forces),
        ..ShellState::default()
    };
    let mut window = Window::new(snap, shell);
    let drawn = window.settled();
    assert!(drawn.shows("Readiness"));
    assert!(drawn.shows("Fleet 1"));
    assert!(drawn.shows("At anchor"));
    // A fleet can patrol any sea lane, and nothing binds it to one yet.
    let missions = drawn.texts.iter().filter(|text| text.text == "None");
    assert_eq!(missions.count(), 1);

    // Simulate two MoveFormation commands for the same formation on the same day:
    // the first (London) takes effect, the second (Manchester) is ignored by sim.
    let london = NodeId(0);
    let manchester = NodeId(1);
    window.snapshot.waiting = vec![
        WorldCommand::MoveFormation {
            country: BRITAIN,
            formation: fleet,
            node: london,
        },
        WorldCommand::MoveFormation {
            country: BRITAIN,
            formation: fleet,
            node: manchester,
        },
    ];
    assert_eq!(window.facts().pending_move(fleet), Some(london));
    let drawn = window.settled();
    assert!(drawn.shows("→ Ordered to London"));
    assert!(!drawn.shows("→ Ordered to Manchester"));
    assert!(!drawn.shows("Move to…"));
}
