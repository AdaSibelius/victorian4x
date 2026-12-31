//! Groups of rows on F1 and F3: what they hold, how they open, and how they are ordered.

use std::collections::BTreeSet;

use defs::{GoodId, Measure, NodeId, Snapshot};
use egui::Pos2;

use super::ledgers::pane;
use super::{Drawn, Window, CAMPAIGN, CHANNEL_1836};
use crate::facts::Facts;
use crate::selection::Subject;
use crate::shell::{DockSide, MarketsBy, OpenMarkets, Scope, Screen, ShellState};

const LONDON: NodeId = NodeId(0);
const GRAIN: GoodId = GoodId(0);
const COAL: GoodId = GoodId(1);

fn markets(snapshot: Snapshot, by: MarketsBy, scope: Scope) -> Window {
    let shell = ShellState {
        docked: Some(Screen::Markets),
        dock_side: DockSide::Below,
        markets_by: by,
        scope,
        inspector_open: true,
        event_log_open: false,
        ..ShellState::default()
    };
    Window::new(snapshot, shell).tall()
}

/// The title of a column. The choice of what to group by reads the same, but stands above it.
pub fn title(drawn: &Drawn, name: &str) -> Pos2 {
    let texts = pane(drawn, Screen::Markets).into_iter();
    let named = texts.filter(|text| text.text.trim_end_matches([' ', '⏷', '⏶']) == name);
    let lowest = named.max_by(|a, b| a.center.y.total_cmp(&b.center.y));
    lowest.expect(name).center
}

/// The first texts of the rows of F3, from top to bottom, without the titles of the columns.
pub fn first_column(drawn: &Drawn, name: &str) -> Vec<String> {
    let below = title(drawn, name).y + 5.0;
    let texts = pane(drawn, Screen::Markets);
    let mut rows: Vec<_> = texts.iter().filter(|t| t.center.y > below).collect();
    rows.sort_by(|a, b| {
        let line = |text: &&super::Text| (text.center.y / 8.0).round();
        let order = line(a).total_cmp(&line(b));
        order.then(a.center.x.total_cmp(&b.center.x))
    });
    let rows = rows.chunk_by(|a, b| (a.center.y - b.center.y).abs() < 8.0);
    rows.map(|row| row[0].text.clone()).collect()
}

fn set(snapshot: &mut Snapshot, measure: Measure, value: f64) {
    let figure = snapshot.figures.get_mut(&measure);
    figure.expect("it is projected").value = value;
}

/// Prices at their normal level everywhere.
fn calm() -> Snapshot {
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
fn every_market_is_in_one_group_and_can_be_reached_through_it() {
    let defs = &CHANNEL_1836;
    let facts = Facts {
        defs,
        snapshot: &CAMPAIGN,
    };
    for scope in [Scope::Ours, Scope::World] {
        let listed = CAMPAIGN.markets.iter();
        let listed = listed.filter(|row| scope == Scope::World || facts.is_ours(row.node));
        let listed: BTreeSet<_> = listed
            .map(|row| (facts.good(row.good), facts.node(row.node)))
            .collect();
        for (by, title, all) in [
            (MarketsBy::Good, "Good", "⏴ All goods"),
            (MarketsBy::Place, "Place", "⏴ All places"),
        ] {
            let mut window = markets(CAMPAIGN.clone(), by, scope);
            let groups = first_column(&window.settled(), title);
            let mut reached = Vec::new();
            for group in &groups {
                window.click(group);
                let of_group = if by == MarketsBy::Good {
                    "Place"
                } else {
                    "Good"
                };
                let name = group.trim_start_matches("⏵ ");
                for row in first_column(&window.settled(), of_group) {
                    reached.push(match by {
                        MarketsBy::Good => (name.to_owned(), row),
                        _ => (row, name.to_owned()),
                    });
                }
                window.click(all);
            }
            assert_eq!(first_column(&window.settled(), title), groups);
            assert_eq!(reached.len(), listed.len(), "{scope:?} {by:?}");
            let reached: BTreeSet<_> = reached
                .iter()
                .map(|(good, place)| (good.as_str(), place.as_str()))
                .collect();
            assert_eq!(reached, listed, "{scope:?} {by:?}");
        }
    }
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
    let row = drawn.position("⏵ Grain").y;
    let texts = pane(&drawn, Screen::Markets).into_iter();
    let mut texts: Vec<_> = texts.filter(|t| (t.center.y - row).abs() < 8.0).collect();
    texts.sort_by(|a, b| a.center.x.total_cmp(&b.center.x));
    let texts: Vec<_> = texts.iter().map(|text| text.text.as_str()).collect();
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

    window.shell.markets_by = MarketsBy::Place;
    window.shell.open_markets = None;
    let marked = window.settled().count_fill(fill) - before;
    assert_eq!(marked, columns, "the row of London");
}

fn first_row_of(drawn: &Drawn, name: &str) -> Pos2 {
    let texts = pane(drawn, Screen::Markets);
    let found = texts.into_iter().find(|text| text.text == name);
    found.expect(name).center
}

#[test]
fn a_group_out_of_scope_gives_way_to_the_list_of_groups() {
    let paris = CHANNEL_1836.scenario.nodes.ids();
    let mut paris = paris.filter(|node| CHANNEL_1836.scenario.nodes[*node].name == "Paris");
    let paris = paris.next().expect("it is on the map");
    let mut window = markets(CAMPAIGN.clone(), MarketsBy::Place, Scope::World);
    window.click("⏵ Paris");
    assert_eq!(window.shell.open_markets, Some(OpenMarkets::At(paris)));
    assert!(window.settled().shows("⏴ All places"));
    window.click("Own country");
    let drawn = window.settled();
    assert!(drawn.shows("⏵ London") && !drawn.shows("⏵ Paris"));
    assert!(!drawn.shows("⏴ All places"));
}

#[test]
fn an_alert_that_is_selected_marks_its_kind_and_its_good_on_f1() {
    let mut snapshot = calm();
    set(&mut snapshot, Measure::PriceOverNormal(LONDON, GRAIN), 0.6);
    set(&mut snapshot, Measure::PriceOverNormal(LONDON, COAL), 0.6);
    let mut window = markets(snapshot, MarketsBy::Good, Scope::Ours);
    window.shell.docked = Some(Screen::Cabinet);
    let fill = window.ctx.style().visuals.selection.bg_fill;
    let before = window.settled().count_fill(fill);
    window.shell.selection = Some(Subject::Market(LONDON, COAL).into());
    let marked = window.settled().count_fill(fill) - before;
    assert_eq!(marked, 5, "the row of shortages");
    window.click("⏵ Shortage");
    let marked = window.settled().count_fill(fill) - before;
    assert_eq!(marked, 5, "the row of coal, and not that of grain");
}
