//! Everything on the screens can be read: no text covers another or is cut off.

use std::sync::Arc;

use defs::{Figure, Measure, Snapshot};
use egui::Vec2;

use super::drawn::{Drawn, Text};
use super::earth_map::{EARTH_1836, EARTH_SNAPSHOT};
use super::Window;
use crate::shell::{Screen, ShellState};
use crate::ui::{use_theme, MIN_WINDOW_SIZE};

/// The window that the app opens.
pub const USUAL: Vec2 = egui::vec2(1440.0, 900.0);

pub fn on_earth(snapshot: Snapshot, size: Vec2, shell: ShellState) -> Window {
    let window = Window {
        defs: Arc::clone(&EARTH_1836),
        size,
        ..Window::new(snapshot, shell)
    };
    use_theme(&window.ctx);
    window
}

/// The texts of the top bar and of the open screen. What the map writes lies under its legend
/// and its controls, and the event log is a list of its own.
fn panels(drawn: &Drawn, screen: Option<Screen>) -> Vec<&Text> {
    let all = || drawn.texts.iter();
    let top = all().find(|it| it.text == "F1 Cabinet");
    let top = top.expect("the top bar is there").area.max.y;
    let log = all().find(|it| it.text.to_lowercase().contains("event log ("));
    let log = log.map_or(f32::INFINITY, |it| it.area.min.y);
    let left = screen.map_or(f32::INFINITY, |it| drawn.title(it).x.min - 1.0);
    let of_panels = |it: &&Text| {
        let is_in_pane = it.x.max > left && it.center.y < log;
        !it.text.trim().is_empty() && (it.center.y < top || is_in_pane)
    };
    all().filter(of_panels).collect()
}

pub fn assert_nothing_covered(drawn: &Drawn, screen: Option<Screen>, name: &str) {
    let texts = panels(drawn, screen);
    for (index, text) in texts.iter().enumerate() {
        for other in &texts[index + 1..] {
            let shared = text.area.intersect(other.area).size();
            let is_covered = shared.x > 1.0 && shared.y > 1.0;
            assert!(!is_covered, "{name}: {text:?} and {other:?}");
        }
    }
}

pub fn assert_nothing_cut_off(drawn: &Drawn, screen: Option<Screen>, name: &str) {
    for text in panels(drawn, screen) {
        assert!(!text.is_cut_off, "{name}: {text:?}");
    }
}

/// The longest numbers of a year in which much goes wrong.
fn in_trouble() -> Snapshot {
    let mut snapshot = EARTH_SNAPSHOT.clone();
    let player = EARTH_1836.scenario.player.expect("Britain is played");
    for (measure, value) in [
        (Measure::Treasury(player), -12_600_000.0),
        (Measure::WeekNet(player), -113_000.0),
        (Measure::Bureaucracy(player), -1_234.0),
        (Measure::ResearchPoints(player), 125.0),
        (Measure::PriceIndex(player), 1.11),
        (Measure::AverageStandardOfLiving(player), 15.6),
        (Measure::NationalFreightLoad(player), 0.995),
        (Measure::NationalReadiness(player), 0.948),
        (Measure::Unrest(player), 0.103),
    ] {
        let terms = Vec::new();
        snapshot.figures.insert(measure, Figure { value, terms });
    }
    snapshot
}

#[test]
fn the_top_bar_has_two_rows_in_the_smallest_window() {
    let mut window = on_earth(in_trouble(), MIN_WINDOW_SIZE, ShellState::default());
    let drawn = window.settled();
    let row_of = |name: &str| drawn.position(name).y;
    let indicators = [
        "Treasury",
        "−£12.6M",
        "−£113k",
        "Bureaucracy",
        "−1,234",
        "Research",
        "125",
        "Prices",
        "+111%",
        "Living std",
        "15.6",
        "Freight",
        "99.5%",
        "Readiness",
        "94.8%",
        "Unrest",
        "10.3%",
    ];
    for name in indicators {
        let apart = (row_of(name) - row_of("+1 day")).abs();
        assert!(apart < 3.0, "{name} is {apart} below the date");
    }
    let screens = Screen::ALL.map(|it| format!("{} {}", it.key().name(), it.label()));
    let others = ["M Map", "⌘K", "Watch list", "Inspector", "🔊"].map(str::to_owned);
    for name in screens.iter().chain(&others) {
        let apart = (row_of(name) - row_of("F1 Cabinet")).abs();
        assert!(apart < 3.0, "{name} is {apart} below the first button");
    }
    assert_nothing_covered(&drawn, None, "top bar");
    assert_nothing_cut_off(&drawn, None, "top bar");

    // Each of the two numbers of alerts can grow by a digit.
    let named = |name: &str| drawn.texts.iter().find(|it| it.text == name);
    let [last, next] = ["F11 Research", "⌘K"].map(|name| named(name).expect("a button").x);
    let paddings = 8.0;
    let free = next.min - last.max - paddings;
    let digits = [
        drawn.alerts_on("F1 Cabinet"),
        drawn.alerts_on("F10 Diplomacy"),
    ]
    .map(|count| count.map_or(0, |count| count.to_string().len()));
    let missing = 4 - digits.iter().sum::<usize>();
    assert!(free > 6.0 * missing as f32, "{free} are free, {digits:?}");
}
