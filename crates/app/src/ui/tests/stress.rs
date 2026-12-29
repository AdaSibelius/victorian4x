//! The world of `--stress`, in the window that it opens with.

use std::sync::Arc;

use defs::{Defs, Scenario, TickSpeed};
use egui::{Event, Modifiers, MouseWheelUnit};
use runner::Projector;
use sim::World;

use super::ledgers::{is_number, pane};
use super::{Text, Window, CHANNEL_1836};
use crate::facts::numbers::rounded;
use crate::shell::{Screen, ShellState};
use crate::stress;

/// How many rows a ledger has, from the scenario alone.
type Count = fn(&Scenario) -> usize;

const LEDGERS: [(Screen, Count); 3] = [
    (Screen::Markets, |scenario| scenario.nodes.len() * 10),
    (Screen::Production, |scenario| scenario.buildings.len()),
    (Screen::Population, |scenario| scenario.pops.len()),
];

#[test]
fn ledgers_of_500_rows_scroll_to_their_last_row_and_explain_it() {
    let small = Defs::clone(&CHANNEL_1836);
    let shell = stress::shell(&small);
    let defs = Arc::new(stress::enlarge(small));
    let mut world = World::new(Arc::clone(&defs), 42);
    // Until the first market, so that every number has terms.
    for _ in 0..7 {
        world.tick_day();
    }
    let snapshot = Projector::default().snapshot(&world, TickSpeed::Pause, None);
    let last_node = &defs.scenario.nodes.last().expect("there are nodes").name;
    for (screen, count) in LEDGERS {
        let rows = count(&defs.scenario);
        assert!(rows >= stress::ROWS, "{screen:?} has {rows} rows");
        let shell = ShellState {
            docked: Some(screen),
            inspector_open: true,
            overlay_open: false,
            ..shell.clone()
        };
        let mut window = Window {
            defs: Arc::clone(&defs),
            ..Window::new(snapshot.clone(), shell)
        };
        let top = pane(&window.settled(), screen);
        assert!(
            !top.iter().any(|text| text.text == *last_node),
            "{screen:?}"
        );

        let middle = top[top.len() / 2].center;
        window.frame(vec![Event::PointerMoved(middle)]);
        window.frame(vec![Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -1e6),
            modifiers: Modifiers::NONE,
        }]);
        let end = pane(&window.settled(), screen);
        let of_last_row = |text: &&Text| text.text == *last_node;
        let row = end.iter().filter(of_last_row).map(|text| text.center.y);
        let row = row.fold(f32::MIN, f32::max);
        assert!(row > 0.0, "{screen:?} does not scroll to {last_node}");
        let in_row = |text: &&Text| is_number(text) && (text.center.y - row).abs() < 8.0;
        let number = end.iter().find(in_row).expect("a number in the last row");
        window.click_at(number.center);
        let chosen = window.shell.selection.expect("a click selects it");
        let measure = chosen.measure.expect("a number has a measure");
        let figure = window.facts().figure(measure).expect("it exists");
        assert_eq!(rounded(measure, figure.value), number.text, "{screen:?}");
        let total: f64 = figure.terms.iter().map(|term| term.amount).sum();
        assert!((total - figure.value).abs() < 0.01, "{measure:?}");
    }
}
