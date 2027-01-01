//! The line of the last ten years in the Inspector.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::Arc;

use defs::{CountryId, Date, Figure, GoodId, History, Measure, NodeId, Snapshot};

use super::figures::packed;
use super::{Window, CAMPAIGN};
use crate::shell::ShellState;
use crate::ui::inspector::sparkline::{label, series};

const GRAIN_IN_LONDON: Measure = Measure::Price(NodeId(0), GoodId(0));
const NET: Measure = Measure::WeekNet(CountryId(0));
const TREASURY: Measure = Measure::Treasury(CountryId(0));

fn inspecting(measure: Measure, snapshot: Snapshot) -> Window {
    let mut shell = ShellState::default();
    shell.select(measure);
    Window::new(snapshot, shell)
}

/// The campaign as if 67 weeks had passed, 100 pounds each at first and 40 in the last 52. They
/// are a quarter of 13 weeks, one of 2 so far, and 52 weeks.
fn after_67_weeks() -> Snapshot {
    let mut history = History::default();
    let mut ends = Date::new(1836, 1, 7).expect("a day");
    for week in 0..67_u32 {
        let net = if week < 15 { 100.0 } else { 40.0 };
        let figures = [(NET, net), (TREASURY, week.into())];
        let figures = figures.map(|(measure, value)| {
            let terms = Cow::default();
            (measure, Figure { value, terms })
        });
        history = history.with_week(week.into(), ends, &packed(BTreeMap::from(figures)));
        ends = (0..7).fold(ends, |day, _| day.next_day());
    }
    let mut snapshot = Snapshot::clone(&CAMPAIGN);
    snapshot.history = Arc::new(history);
    snapshot.days_elapsed = 67 * 7;
    snapshot
}

#[test]
fn the_line_covers_every_week_and_today() {
    let window = inspecting(GRAIN_IN_LONDON, CAMPAIGN.clone());
    let line = series(window.facts(), GRAIN_IN_LONDON);
    // 140 days are 20 complete weeks, and the first day of another.
    assert_eq!(line.points.len(), 21);
    assert!(line.points.is_sorted_by(|a, b| a[0] < b[0]));
    let now = window.facts().value(GRAIN_IN_LONDON);
    assert_eq!(line.points.last().map(|point| point[1]), now);
    assert_eq!(line.change, None, "no week is a year old yet");
}

#[test]
fn quarters_and_weeks_make_one_line_on_one_scale() {
    let window = inspecting(NET, after_67_weeks());
    let line = series(window.facts(), NET);
    // Two quarters, 52 weeks, and today.
    assert_eq!(line.points.len(), 55);
    assert!(line.points.is_sorted_by(|a, b| a[0] < b[0]));
    // Weeks 0 to 12, 13 and 14, and then each by itself. A quarter shows its average week.
    assert_eq!(
        line.points[..3],
        [[6.0, 100.0], [13.5, 100.0], [15.0, 40.0]]
    );
    // What there was at the end of a quarter stands at its end.
    let line = series(window.facts(), TREASURY);
    assert_eq!(line.points[..3], [[12.0, 12.0], [14.0, 14.0], [15.0, 15.0]]);
}

#[test]
fn the_inspector_says_where_quarters_give_way_to_weeks() {
    // Fifteen weeks after New Year's Day 1836 are over on 14 April.
    let mut window = inspecting(NET, after_67_weeks());
    let drawn = window.settled();
    let flow =
        "Left of the dotted line (14 Apr 1836), each point is a quarter’s average week; right \
 of it, a single week.";
    assert!(drawn.shows(flow));
    let change = series(window.facts(), NET).change;
    assert_eq!(change, Some((14.5, Date::new(1836, 4, 14).expect("a day"))));

    let mut window = inspecting(TREASURY, after_67_weeks());
    let state =
        "Left of the dotted line (14 Apr 1836), each point is the end of a quarter; right of \
 it, of a week.";
    assert!(window.settled().shows(state));

    let young = inspecting(GRAIN_IN_LONDON, CAMPAIGN.clone()).settled();
    assert!(!young
        .texts
        .iter()
        .any(|text| text.text.contains("dotted line")));
}

#[test]
fn the_pointer_reads_the_nearest_quarter_or_week_wherever_it_is() {
    let window = inspecting(NET, after_67_weeks());
    let facts = window.facts();
    let read = |measure, week| label(facts, measure, &series(facts, measure).points, week);
    let first_quarter = "+£100 in an average week\n+£1,300 in the quarter to 31 Mar 1836";
    assert_eq!(read(NET, 6.0), first_quarter);
    assert_eq!(read(NET, 8.7), first_quarter, "between two points");
    assert_eq!(
        read(TREASURY, 12.0),
        "£12\nat the end of the quarter to 31 Mar 1836"
    );
    // 469 days have passed. Week 60 ended when 426 had, six weeks and a day ago.
    assert_eq!(read(NET, 60.3), "+£40\n6 weeks ago");
}
