//! Ledgers with the thousands of rows that the Earth map brings.

use std::sync::Arc;
use std::time::Instant;

use defs::{GoodId, Measure};
use egui::{pos2, Event, Modifiers, MouseWheelUnit};

use super::earth_map::{earth_with_trade, EARTH_1836};
use super::figures::set;
use super::grouped::first_column;
use super::ledgers::pane;
use super::Window;
use crate::shell::{
    BuildingsBy, Groups, MarketsBy, OpenMarkets, PopsBy, Scope, Screen, ShellState,
};

const GRAIN: OpenMarkets = OpenMarkets::Of(GoodId(0));
const COAL: OpenMarkets = OpenMarkets::Of(GoodId(1));

fn markets(by: MarketsBy, open: Option<OpenMarkets>, scope: Scope) -> Window {
    let shell = ShellState {
        docked: Some(Screen::Markets),
        groups: Groups {
            markets_by: by,
            open_markets: open,
            ..Groups::default()
        },
        scope,
        inspector_open: true,
        event_log_open: false,
        ..ShellState::default()
    };
    Window {
        defs: Arc::clone(&EARTH_1836),
        size: egui::vec2(1440.0, 900.0),
        ..Window::new(earth_with_trade(|_| true), shell)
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
        set(&mut window.snapshot, price_there, price);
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
    window.shell.groups.open_markets = Some(COAL);
    assert_eq!(top(&mut window), first);
}

/// `earth_map_renders_all_lenses_within_frame_budget` has no ledger open. The table that looked
/// its figures up while it sorted, in every frame, took 0.4 s for each on World in a release build.
#[test]
#[ignore = "perf: the stage `perf-app` of the perf tier runs it"]
fn earth_ledgers_keep_to_the_frame_budget() {
    let limit_ms = if cfg!(debug_assertions) { 120.0 } else { 8.3 };
    let by_place = Groups {
        markets_by: MarketsBy::Place,
        buildings_by: BuildingsBy::Place,
        pops_by: PopsBy::Place,
        ..Groups::default()
    };
    let grain = Groups {
        open_markets: Some(GRAIN),
        ..Groups::default()
    };
    let mut lists = vec![
        (Screen::Markets, grain.clone(), "Price"),
        (Screen::Companies, Groups::flat(), "Cash"),
        (Screen::Logistics, Groups::flat(), "Load"),
        (Screen::Logistics, Groups::default(), "Load"),
    ];
    for (screen, column) in [
        (Screen::Markets, "Price"),
        (Screen::Production, "Workers"),
        (Screen::Population, "Living std"),
    ] {
        let by_default = (screen, Groups::default(), column);
        lists.extend([
            (screen, Groups::flat(), column),
            by_default,
            (screen, by_place.clone(), column),
        ]);
    }
    // Without alerts, F1 has no table to sort.
    let mut lists: Vec<_> = lists
        .into_iter()
        .map(|it| (it.0, it.1, Some(it.2)))
        .collect();
    lists.push((Screen::Cabinet, Groups::default(), None));
    let mut window = markets(MarketsBy::Nothing, None, Scope::World);
    for (screen, groups, column) in lists {
        let how = [
            (Groups::flat(), "flat"),
            (Groups::default(), "in groups"),
            (by_place.clone(), "by place"),
            (grain.clone(), "grain"),
        ];
        let how = how.into_iter().find(|(known, _)| *known == groups);
        let how = how.expect("it is one of these").1;
        let name = format!("{screen:?} {how}, sorted by {column:?}");
        window.shell.docked = Some(screen);
        window.shell.groups = groups;
        let texts = pane(&window.settled(), screen);
        if let Some(column) = column {
            let title = texts.iter().find(|text| text.text == column);
            window.click_at(title.unwrap_or_else(|| panic!("no {name}")).center);
        }
        window.settled();
        let mut frames = [0; 9].map(|_| {
            let start = Instant::now();
            window.frame(Vec::new());
            start.elapsed().as_secs_f64() * 1000.0
        });
        frames.sort_by(f64::total_cmp);
        let median = frames[frames.len() / 2];
        println!("{median:.2} ms: {name}");
        assert!(median <= limit_ms, "{name} takes {median:.1} ms a frame");
    }
}

/// Each day brings a new snapshot, and the first frame after it works out every list anew. By
/// price, it also looks up whether each good is traded. That took 23 ms in a release build in a
/// container, where it now takes 9 ms; the display of the operator has 8.3 ms for a frame.
#[test]
#[ignore = "perf: the stage `perf-app` of the perf tier runs it"]
fn the_first_frame_of_a_day_with_all_markets_keeps_to_the_frame_budget() {
    let limit_ms = if cfg!(debug_assertions) { 120.0 } else { 12.0 };
    for column in ["Price", "Stock"] {
        let mut window = markets(MarketsBy::Nothing, None, Scope::World);
        window.settled();
        window.click(column);
        window.settled();
        let mut frames = [0; 9].map(|_| {
            window.snapshot.days_elapsed += 1;
            let start = Instant::now();
            window.frame(Vec::new());
            start.elapsed().as_secs_f64() * 1000.0
        });
        frames.sort_by(f64::total_cmp);
        let median = frames[frames.len() / 2];
        println!("{median:.2} ms: first frame of a day, all markets by {column}");
        assert!(median <= limit_ms, "by {column}: {median:.1} ms");
    }
}
