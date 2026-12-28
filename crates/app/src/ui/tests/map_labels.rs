//! Names on the map stay readable.

use super::{Window, CAMPAIGN};
use crate::shell::ShellState;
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
