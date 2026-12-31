//! Groups of rows on F1 to F6: what they say, how they are ordered, and which stand out.

mod alerts;
mod opening;
mod order;
mod reaching;
mod selecting;
mod summing;
mod widths;

use defs::{GoodId, Measure, NodeId, Snapshot};
use egui::Pos2;

use super::ledgers::pane;
use super::{Drawn, Text, Window, CAMPAIGN, CHANNEL_1836};
use crate::facts::Facts;
use crate::selection::Subject;
use crate::shell::{DockSide, Groups, MarketsBy, Scope, Screen, ShellState};

pub const LONDON: NodeId = NodeId(0);
pub const GRAIN: GoodId = GoodId(0);
pub const COAL: GoodId = GoodId(1);

pub fn markets(snapshot: Snapshot, by: MarketsBy, scope: Scope) -> Window {
    let shell = ShellState {
        docked: Some(Screen::Markets),
        dock_side: DockSide::Below,
        groups: Groups {
            markets_by: by,
            ..Groups::default()
        },
        scope,
        inspector_open: true,
        event_log_open: false,
        ..ShellState::default()
    };
    Window::new(snapshot, shell).tall()
}

/// The title of a column. The choice of what to group by reads the same, but stands above it.
pub fn title(drawn: &Drawn, name: &str) -> Pos2 {
    title_on(drawn, Screen::Markets, name)
}

fn title_on(drawn: &Drawn, screen: Screen, name: &str) -> Pos2 {
    let texts = main_table(drawn, screen).into_iter();
    let named = texts.filter(|text| text.text.trim_end_matches([' ', '⏷', '⏶']) == name);
    let lowest = named.max_by(|a, b| a.center.y.total_cmp(&b.center.y));
    lowest.expect(name).center
}

/// The first texts of the rows of F3, from top to bottom, without the titles of the columns.
pub fn first_column(drawn: &Drawn, name: &str) -> Vec<String> {
    first_column_on(drawn, Screen::Markets, name)
}

/// Without the construction queues on F4.
fn main_table(drawn: &Drawn, screen: Screen) -> Vec<Text> {
    let mut texts = pane(drawn, screen);
    let queues = texts.iter().find(|text| text.text == "Construction");
    if let Some(queues) = queues.map(|text| text.center.y - 5.0) {
        texts.retain(|text| text.center.y < queues);
    }
    texts
}

/// The same on any screen.
fn first_column_on(drawn: &Drawn, screen: Screen, name: &str) -> Vec<String> {
    let below = title_on(drawn, screen, name).y + 5.0;
    let texts = main_table(drawn, screen);
    let mut rows: Vec<_> = texts.iter().filter(|t| t.center.y > below).collect();
    rows.sort_by(|a, b| {
        let line = |text: &&Text| (text.center.y / 8.0).round();
        let order = line(a).total_cmp(&line(b));
        order.then(a.center.x.total_cmp(&b.center.x))
    });
    let rows = rows.chunk_by(|a, b| (a.center.y - b.center.y).abs() < 8.0);
    rows.map(|row| row[0].text.clone()).collect()
}

/// What the row that starts with `name` says, from left to right.
fn row(drawn: &Drawn, name: &str) -> Vec<String> {
    row_on(drawn, Screen::Markets, name)
}

fn row_on(drawn: &Drawn, screen: Screen, name: &str) -> Vec<String> {
    let line = drawn.position(name).y;
    let texts = pane(drawn, screen).into_iter();
    let mut texts: Vec<_> = texts.filter(|t| (t.center.y - line).abs() < 8.0).collect();
    texts.sort_by(|a, b| a.center.x.total_cmp(&b.center.x));
    texts.iter().map(|text| text.text.clone()).collect()
}

/// A ledger of the small map with room for all of its rows.
fn ledger(snapshot: Snapshot, screen: Screen, groups: Groups, scope: Scope) -> Window {
    let shell = ShellState {
        docked: Some(screen),
        scope,
        groups,
        inspector_open: true,
        event_log_open: false,
        ..ShellState::default()
    };
    let mut window = Window::new(snapshot, shell).tall();
    window.size.y *= 2.0;
    window
}

pub fn set(snapshot: &mut Snapshot, measure: Measure, value: f64) {
    let figure = snapshot.figures.get_mut(&measure);
    figure.expect("it is projected").value = value;
}

/// Prices at their normal level everywhere.
pub fn calm() -> Snapshot {
    let mut snapshot = CAMPAIGN.clone();
    for (measure, figure) in &mut snapshot.figures {
        match measure {
            Measure::Price(..) => figure.value = 10.0,
            Measure::PriceOverNormal(..) => figure.value = 0.0,
            _ => {}
        }
    }
    snapshot
}

#[test]
fn a_group_names_its_two_ends_and_says_how_far_a_shortage_goes() {
    let defs = &CHANNEL_1836;
    let mut snapshot = calm();
    let facts = Facts {
        defs,
        snapshot: &CAMPAIGN,
    };
    let ours: Vec<NodeId> = facts.our_nodes().collect();
    let abroad = snapshot.owners.ids().find(|node| !ours.contains(node));
    // Grain is short from 50% on, so at two of our places. Abroad it is dearer still.
    set(&mut snapshot, Measure::PriceOverNormal(ours[0], GRAIN), 0.5);
    set(
        &mut snapshot,
        Measure::PriceOverNormal(ours[1], GRAIN),
        0.49,
    );
    set(&mut snapshot, Measure::PriceOverNormal(ours[2], GRAIN), 0.7);
    set(&mut snapshot, Measure::Price(ours[2], GRAIN), 17.0);
    set(&mut snapshot, Measure::Price(ours[3], GRAIN), 4.0);
    let abroad = Measure::Price(abroad.expect("there are others"), GRAIN);
    set(&mut snapshot, abroad, 99.0);

    let mut window = markets(snapshot, MarketsBy::Good, Scope::Ours);
    let drawn = window.settled();
    let texts = row(&drawn, "⏵ Grain");
    let extent = format!("2 of {} places", ours.len());
    let (dearest, cheapest) = (facts.node(ours[2]), facts.node(ours[3]));
    let expected = [
        "⏵ Grain",
        &extent,
        dearest,
        "£17.00",
        "+70.0%",
        cheapest,
        "£4.00",
    ];
    assert_eq!(texts, expected);

    window.click("⏵ Grain");
    assert!(window.settled().shows(&format!("Short in {extent}")));
}

#[test]
fn groups_are_ordered_by_how_far_they_go_and_not_by_their_words() {
    let mut snapshot = calm();
    let nodes: Vec<NodeId> = snapshot.owners.ids().collect();
    assert!(nodes.len() > 10);
    // "9 of 12 places" would come before "10 of 12 places" as a text.
    for (good, places) in [(GRAIN, 9), (COAL, 10)] {
        for node in &nodes[..places] {
            set(&mut snapshot, Measure::PriceOverNormal(*node, good), 0.6);
        }
    }
    let mut window = markets(snapshot, MarketsBy::Good, Scope::World);
    let goods = first_column(&window.settled(), "Good");
    assert_eq!(goods[..2], ["⏵ Grain", "⏵ Coal"], "as they are defined");
    window.click("Short in");
    let goods = first_column(&window.settled(), "Good");
    assert_eq!(goods[..2], ["⏵ Coal", "⏵ Grain"]);
    let name = title(&window.settled(), "Good");
    window.click_at(name);
    let goods = first_column(&window.settled(), "Good");
    assert!(goods.is_sorted() && goods.len() == CHANNEL_1836.goods.len());
}

#[test]
fn an_order_within_a_group_holds_for_the_next_group_too() {
    let mut snapshot = calm();
    let nodes: Vec<NodeId> = snapshot.owners.ids().collect();
    let name = |node: NodeId| CHANNEL_1836.scenario.nodes[node].name.clone();
    set(&mut snapshot, Measure::Price(nodes[3], GRAIN), 12.0);
    set(&mut snapshot, Measure::Price(nodes[5], GRAIN), 14.0);
    set(&mut snapshot, Measure::Price(nodes[4], COAL), 13.0);
    let mut window = markets(snapshot, MarketsBy::Good, Scope::World);
    window.click("⏵ Grain");
    window.click("Price");
    let places = first_column(&window.settled(), "Place");
    assert_eq!(places[..2], [name(nodes[5]), name(nodes[3])]);
    // Of equals, the first one on the map.
    assert_eq!(places[2], name(nodes[0]));
    window.click("⏴ All goods");
    window.click("⏵ Coal");
    let places = first_column(&window.settled(), "Place");
    assert_eq!(places[..2], [name(nodes[4]), name(nodes[0])]);
}

#[test]
fn what_is_selected_stands_out_in_its_group_and_in_the_list_of_groups() {
    let mut window = markets(CAMPAIGN.clone(), MarketsBy::Good, Scope::Ours);
    let fill = window.ctx.style().visuals.selection.bg_fill;
    let columns = 7;
    let before = window.settled().count_fill(fill);
    window.shell.selection = Some(Subject::Market(LONDON, GRAIN).into());
    let marked = window.settled().count_fill(fill) - before;
    assert_eq!(marked, columns, "one row of seven columns");
    // All goods are traded in London, so none of them stands out for it.
    window.shell.selection = Some(Subject::Node(LONDON).into());
    assert_eq!(window.settled().count_fill(fill), before);

    window.click("⏵ Grain");
    assert_eq!(window.settled().count_fill(fill) - before, columns + 1);
    // A click on the row selects the market, and one on the name of the place selects that.
    window.shell.selection = None;
    let london = first_row_of(&window.settled(), "London");
    window.click_at(london);
    let chosen = window.shell.selection.map(|chosen| chosen.subject);
    assert_eq!(chosen, Some(Subject::Node(LONDON)));

    window.shell.groups.markets_by = MarketsBy::Place;
    window.shell.groups.open_markets = None;
    let marked = window.settled().count_fill(fill) - before;
    assert_eq!(marked, columns, "the row of London");
}

fn first_row_of(drawn: &Drawn, name: &str) -> Pos2 {
    let texts = pane(drawn, Screen::Markets);
    let found = texts.into_iter().find(|text| text.text == name);
    found.expect(name).center
}

/// Raw cotton is the dearest good here in pounds, but the furthest from its normal price is coal.
#[test]
fn a_place_names_the_goods_furthest_from_their_normal_price() {
    const COTTON: GoodId = GoodId(3);
    let mut snapshot = calm();
    for (good, price, rise) in [(GRAIN, 5.0, -0.4), (COAL, 16.0, 0.6), (COTTON, 90.0, 0.55)] {
        set(&mut snapshot, Measure::Price(LONDON, good), price);
        let rise_there = Measure::PriceOverNormal(LONDON, good);
        set(&mut snapshot, rise_there, rise);
    }
    // The cheapest good in pounds is at its normal price.
    set(&mut snapshot, Measure::Price(LONDON, GoodId(2)), 1.0);
    let mut window = markets(snapshot, MarketsBy::Place, Scope::Ours);
    let extent = format!("2 of {} goods", CHANNEL_1836.goods.len());
    let expected = [
        "⏵ London",
        &extent,
        "Coal",
        "£16.00",
        "+60.0%",
        "Grain",
        "−40.0%",
    ];
    assert_eq!(row(&window.settled(), "⏵ London"), expected);
    window.click("⏵ London");
    assert!(window.settled().shows(&format!("Short of {extent}")));
}
