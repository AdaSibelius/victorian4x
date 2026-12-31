//! Ledgers with the thousands of rows that the Earth map brings.

use std::sync::Arc;
use std::time::Instant;

use defs::{GoodId, Measure};
use egui::{pos2, Event, Modifiers, MouseWheelUnit};

use super::earth_map::{EARTH_1836, EARTH_SNAPSHOT};
use super::grouped::first_column;
use super::Window;
use crate::shell::{MarketsBy, OpenMarkets, Scope, Screen, ShellState};

const GRAIN: OpenMarkets = OpenMarkets::Of(GoodId(0));
const COAL: OpenMarkets = OpenMarkets::Of(GoodId(1));

fn markets(by: MarketsBy, open: Option<OpenMarkets>, scope: Scope) -> Window {
    let shell = ShellState {
        docked: Some(Screen::Markets),
        markets_by: by,
        open_markets: open,
        scope,
        inspector_open: true,
        event_log_open: false,
        ..ShellState::default()
    };
    Window {
        defs: Arc::clone(&EARTH_1836),
        size: egui::vec2(1440.0, 900.0),
        ..Window::new(EARTH_SNAPSHOT.clone(), shell)
    }
}

/// The name of the place in the first row.
fn top(window: &mut Window) -> String {
    first_column(&window.settled(), "Place")[0].clone()
}

#[test]
fn a_kept_order_follows_the_next_snapshot() {
    let mut window = markets(MarketsBy::Good, Some(GRAIN), Scope::World);
    let markets = &window.snapshot.markets;
    let of_grain: Vec<_> = markets.iter().filter(|row| row.good == GoodId(0)).collect();
    let [first, second] = [of_grain[100].node, of_grain[200].node];
    let name = |node| EARTH_1836.scenario.nodes[node].name.clone();
    let raise = |window: &mut Window, node, price| {
        let price_there = Measure::Price(node, GoodId(0));
        let figure = window.snapshot.figures.get_mut(&price_there);
        figure.expect("grain has a price").value = price;
        window.snapshot.days_elapsed += 1;
    };
    raise(&mut window, first, 1_000.0);
    window.click("Price");
    assert_eq!(top(&mut window), name(first));
    raise(&mut window, second, 2_000.0);
    assert_eq!(top(&mut window), name(second));
}

#[test]
fn another_group_starts_at_its_top() {
    let mut window = markets(MarketsBy::Good, Some(GRAIN), Scope::Ours);
    let first = top(&mut window);
    window.frame(vec![Event::PointerMoved(pos2(700.0, 500.0))]);
    window.frame(vec![Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -3_000.0),
        modifiers: Modifiers::NONE,
    }]);
    // The wheel runs out over many frames.
    for _ in 0..5 {
        window.settled();
    }
    assert_ne!(top(&mut window), first);
    window.shell.open_markets = Some(COAL);
    assert_eq!(top(&mut window), first);
}

/// `earth_map_renders_all_lenses_within_frame_budget` has no ledger open. The table that looked
/// its figures up while it sorted, in every frame, took 0.4 s for each on World in a release build.
#[test]
fn earth_ledgers_keep_to_the_frame_budget() {
    let limit_ms = if cfg!(debug_assertions) { 120.0 } else { 8.3 };
    let lists = [
        (MarketsBy::Good, None),
        (MarketsBy::Place, None),
        (MarketsBy::Good, Some(GRAIN)),
        (MarketsBy::Nothing, None),
    ];
    let mut window = markets(MarketsBy::Nothing, None, Scope::World);
    window.click("Price");
    let mut cabinet = window.shell.clone();
    cabinet.docked = Some(Screen::Cabinet);
    let ledgers = lists.map(|(by, open)| {
        let mut shell = window.shell.clone();
        (shell.markets_by, shell.open_markets) = (by, open);
        shell
    });
    for shell in ledgers.into_iter().chain([cabinet]) {
        let name = (shell.docked, shell.markets_by, shell.open_markets);
        window.shell = shell;
        window.settled();
        let mut frames = [0; 9].map(|_| {
            let start = Instant::now();
            window.frame(Vec::new());
            start.elapsed().as_secs_f64() * 1000.0
        });
        frames.sort_by(f64::total_cmp);
        let median = frames[frames.len() / 2];
        println!("{name:?}: {median:.2} ms");
        assert!(median <= limit_ms, "{name:?} takes {median:.1} ms a frame");
    }
}
