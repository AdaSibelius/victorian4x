//! Groups of alerts on F1.

use defs::{Measure, NodeId};

use super::{calm, markets, set, COAL, GRAIN, LONDON};
use crate::selection::Subject;
use crate::shell::{MarketsBy, Scope, Screen};
use crate::ui::tests::Window;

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

#[test]
fn kinds_of_problem_open_to_goods_in_the_order_of_how_far_they_go() {
    let mut snapshot = calm();
    let nodes: Vec<NodeId> = snapshot.owners.ids().collect();
    // All of them ours, for a shortage in ten places.
    let player = snapshot.owners[LONDON];
    for node in &nodes {
        snapshot.owners[*node] = player;
    }
    for (good, places) in [(GRAIN, 9), (COAL, 10)] {
        for node in &nodes[..places] {
            set(&mut snapshot, Measure::PriceOverNormal(*node, good), 0.6);
        }
    }
    let mut window = markets(snapshot, MarketsBy::Good, Scope::Ours);
    window.shell.docked = Some(Screen::Cabinet);
    window.click("⏵ Shortage");
    let coal_is_first = |window: &mut Window| {
        let drawn = window.settled();
        drawn.position("⏵ Coal").y < drawn.position("⏵ Grain").y
    };
    assert!(coal_is_first(&mut window), "the furthest comes first");
    window.click("How far");
    assert!(coal_is_first(&mut window), "the most first");
    // As texts, "10 of" would come before "9 of".
    window.click("How far ⏷");
    assert!(!coal_is_first(&mut window), "the least first");
}
