//! A good that nobody offers and nobody wants at a place has no price there, on any screen.

use defs::{GoodId, Measure, NodeId, Snapshot};

use super::grouped::first_column;
use super::ledgers::pane;
use super::{Window, CAMPAIGN};
use crate::selection::Selection;
use crate::shell::{Groups, MapLens, OpenMarkets, Screen, ShellState};
use crate::ui::map::{legend, lenses};

const LONDON: NodeId = NodeId(0);
const MACHINERY: GoodId = GoodId(7);

fn set(snapshot: &mut Snapshot, measure: Measure, value: f64) {
    let figure = snapshot.figures.get_mut(&measure);
    figure.expect("every market is projected").value = value;
}

/// Machinery is traded at `prices`, one for each of the first places of Britain, and nowhere else.
fn machinery(prices: &[f64]) -> Snapshot {
    let mut snapshot = CAMPAIGN.clone();
    for node in snapshot.owners.ids().collect::<Vec<_>>() {
        let price = prices.get(node.0 as usize);
        let demand = if price.is_some() { 1.0 } else { 0.0 };
        set(&mut snapshot, Measure::Supply(node, MACHINERY), 0.0);
        set(&mut snapshot, Measure::Demand(node, MACHINERY), demand);
        // The base price, which is more than any of `prices`.
        let price = price.copied().unwrap_or(120.0);
        set(&mut snapshot, Measure::Price(node, MACHINERY), price);
    }
    snapshot
}

fn markets(snapshot: Snapshot, groups: Groups) -> Window {
    let shell = ShellState {
        docked: Some(Screen::Markets),
        groups,
        event_log_open: false,
        ..ShellState::default()
    };
    Window::new(snapshot, shell)
}

/// The texts of F3 in the row of `name`, from left to right.
fn row(window: &mut Window, name: &str) -> Vec<String> {
    let texts = pane(&window.settled(), Screen::Markets);
    let title = texts.iter().find(|text| text.text == name);
    let y = title.unwrap_or_else(|| panic!("no row {name}")).center.y;
    let mut row: Vec<_> = texts
        .into_iter()
        .filter(|text| (text.center.y - y).abs() < 5.0)
        .collect();
    row.sort_by(|a, b| a.x.min.total_cmp(&b.x.min));
    row.into_iter().map(|text| text.text).collect()
}

fn of_machinery() -> Groups {
    Groups {
        open_markets: Some(OpenMarkets::Of(MACHINERY)),
        ..Groups::default()
    }
}

#[test]
fn a_market_without_supply_and_demand_says_so_instead_of_a_price() {
    let mut window = markets(machinery(&[]), of_machinery());
    assert_eq!(row(&mut window, "London")[1..3], ["untraded", "–"]);
    // Someone wants it, so there is a price even though nobody sells any.
    let mut window = markets(machinery(&[110.0]), of_machinery());
    assert_eq!(row(&mut window, "London")[1], "£110.00");
}

#[test]
fn untraded_goods_come_after_all_prices_in_either_order() {
    // The first click puts the dearest on top, where the base price of the others would be.
    let mut window = markets(machinery(&[100.0, 110.0]), of_machinery());
    for (title, first, second) in [
        ("Price", "Manchester", "London"),
        ("Price ⏷", "London", "Manchester"),
    ] {
        window.click(title);
        let places = first_column(&window.settled(), "Place");
        assert_eq!(places[..2], [first, second]);
        assert!(places.len() > 2, "{places:?}");
    }
}

#[test]
fn an_untraded_place_is_neither_the_dearest_nor_the_cheapest() {
    let mut window = markets(machinery(&[100.0, 110.0]), Groups::default());
    let row_of_both = row(&mut window, "⏵ Machinery");
    assert!(row_of_both.contains(&"Manchester".to_owned()));
    assert!(row_of_both.contains(&"London".to_owned()));
    assert!(row_of_both.contains(&"£110.00".to_owned()));
    let mut window = markets(machinery(&[]), Groups::default());
    let nowhere = row(&mut window, "⏵ Machinery");
    assert_eq!(nowhere[2..], ["untraded", "–", "untraded"], "{nowhere:?}");
}

#[test]
fn the_inspector_explains_what_the_price_of_an_untraded_good_is() {
    let mut window = markets(machinery(&[]), of_machinery());
    let price = Measure::Price(LONDON, MACHINERY);
    window.shell.select(Selection::from(price));
    let drawn = window.settled();
    let note = "Nobody offered or wanted it last week. Its price would start from this:";
    assert!(drawn.shows(note), "{:?}", drawn.texts);
}

#[test]
fn the_price_lens_leaves_places_without_trade_gray() {
    let lens = MapLens::Price;
    let shell = ShellState {
        lens,
        price_good: Some(MACHINERY),
        ..ShellState::default()
    };
    let mut window = Window::new(machinery(&[110.0]), shell);
    let facts = window.facts();
    let [london, manchester] =
        [LONDON, NodeId(1)].map(|node| lenses::node_visual(facts, lens, Some(MACHINERY), node));
    assert!(london.badge.expect("it has a price").contains("£110.00"));
    assert_eq!(manchester.badge, None);
    assert_eq!(manchester.tooltip_measure, None);
    assert_eq!(manchester.tooltip_note.as_deref(), Some("Not traded here"));
    let report = legend::lens_report(facts, lens, Some(MACHINERY));
    let gray = report.legend.iter().find(|it| it.label == "Not traded");
    assert_eq!(gray.expect("it is explained").color, manchester.fill);
    assert!(!window
        .settled()
        .texts
        .iter()
        .any(|it| it.text.contains("£120")));
}
