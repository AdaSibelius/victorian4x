//! Orders to move from the Fleets & Armies table in F9.

use defs::{Command, CountryId, DesignId, FormationId, NodeId, WorldCommand};
use sim::World;

use super::forces::{building_at, sailing_frigate};
use super::{watched, Window, CHANNEL_1836};
use crate::shell::{Screen, ShellState};

const BRITAIN: CountryId = CountryId(0);

/// A fleet at Liverpool, and `waiting` more ships ordered at London.
fn fleet_at_liverpool(waiting: usize) -> Window {
    let mut world = World::new(CHANNEL_1836.clone(), 42);
    let submit = |world: &mut World, command| world.submit(command).expect("the order is valid");
    let design = WorldCommand::SaveDesign {
        country: BRITAIN,
        parts: sailing_frigate(),
    };
    submit(&mut world, design);
    world.tick_day();
    let london = std::iter::repeat_n("london", waiting);
    for place in std::iter::once("liverpool").chain(london) {
        let order = WorldCommand::OrderUnits {
            country: BRITAIN,
            building: building_at(&world, place, "shipyard"),
            design: DesignId(0),
            count: 1,
        };
        submit(&mut world, order);
    }
    while world.state().forces.formations.node.is_empty() {
        world.tick_day();
    }
    let shell = ShellState {
        docked: Some(Screen::Forces),
        ..ShellState::default()
    };
    Window::new(watched(world, 14), shell)
}

#[test]
fn a_fleet_can_be_sent_away_with_the_mouse_whether_or_not_the_yards_are_busy() {
    for waiting in [0, 2] {
        let mut window = fleet_at_liverpool(waiting);
        assert_eq!(window.snapshot.yard_orders.is_empty(), waiting == 0);
        let before = window.settled();
        let menu = before.position("Move to…");
        window.click_at(menu);
        let open = window.settled();
        // London is also on the map and in the queue.
        let below = |text: &&super::Text| {
            text.text == "London" && (text.center - menu).abs().max_elem() < 60.0
        };
        let choice = open.texts.iter().find(below);
        let choice = choice.unwrap_or_else(|| panic!("the menu opens with {waiting} orders"));
        let sent = window.click_at(choice.center);
        let order = WorldCommand::MoveFormation {
            country: BRITAIN,
            formation: FormationId(0),
            node: NodeId(0),
        };
        assert_eq!(sent, [Command::World(order)]);
    }
}
