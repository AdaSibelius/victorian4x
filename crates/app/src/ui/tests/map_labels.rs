//! Names on the map stay readable.

use egui::Event;

use super::{Window, CAMPAIGN};
use crate::shell::{DockSide, Screen, ShellState};
use crate::ui::map::legend;

#[test]
fn names_on_the_map_keep_out_from_under_the_controls_and_the_legend() {
    let mut window = Window::new(CAMPAIGN.clone(), ShellState::default());
    let before = window.settled().position("Cape Outpost");
    let overlays = legend::overlays(&window.ctx);
    assert_eq!(overlays.len(), 2, "the lens controls and the legend");
    for overlay in overlays {
        // Move the map until the name would be in the middle of the overlay.
        let fitted = window.shell.map_camera;
        window.shell.map_camera.center += (before - overlay.center()) / fitted.zoom;
        let after = window.settled().position("Cape Outpost");
        assert!(!overlay.contains(after), "{after} is under {overlay}");
        window.shell.map_camera = fitted;
    }
}

#[test]
fn the_legend_leaves_the_controls_alone_when_a_screen_is_docked_below() {
    let shell = ShellState {
        docked: Some(Screen::Logistics),
        dock_side: DockSide::Below,
        ..ShellState::default()
    };
    let mut window = Window::new(CAMPAIGN.clone(), shell);
    window.size = egui::vec2(1600.0, 1000.0);
    window.settled();
    let [controls, legend] = legend::overlays(&window.ctx)[..] else {
        panic!("the lens controls and the legend");
    };
    assert!(!controls.intersects(legend), "{controls} and {legend}");
}

#[test]
fn a_place_outside_of_the_map_has_no_name_at_its_edge() {
    let mut window = Window::new(CAMPAIGN.clone(), ShellState::default());
    let drawn = window.settled();
    assert!(drawn.shows("Cape Outpost") && drawn.shows("London"));
    let [cape, height] = [drawn.position("Cape Outpost").y, drawn.map.y];
    // Down until the southernmost place is a bit below the edge.
    let zoom = window.shell.map_camera.zoom;
    window.shell.map_camera.center.y -= (height + 60.0 - cape) / zoom;
    let drawn = window.settled();
    assert!(!drawn.shows("Cape Outpost") && drawn.shows("London"));
}

#[test]
fn what_the_pointer_was_on_before_does_not_squeeze_a_tooltip() {
    let mut window = Window::new(CAMPAIGN.clone(), ShellState::default());
    let drawn = window.settled();
    let [from, to] = ["West African Coast", "Cape Outpost"].map(|name| {
        let node = window.facts().defs.scenario.nodes.ids();
        let mut node = node.filter(|node| window.facts().node(*node) == name);
        super::map::node_screen_pos(&window, node.next().expect("it is on the map"))
    });
    assert!(!drawn.shows("West African Coast – Cape Outpost (Sea Lane)"));
    for place in [from, from + (to - from) * 0.5] {
        window.frame(vec![Event::PointerMoved(place)]);
        window.settled();
    }
    let drawn = window.settled();
    let mut texts = drawn.texts.iter();
    let name = texts.find(|text| text.text.starts_with("West African Coast – Cape"));
    assert_eq!(name.expect("the pointer is on the lane").lines, 1);
}
