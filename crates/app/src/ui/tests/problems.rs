//! Alerts grouped by kind on F1, and how the event log and the sound follow them.

use std::collections::BTreeSet;
use std::sync::{Arc, LazyLock};

use defs::{Date, Measure, PopId, Snapshot};
use sim::World;

use super::ledgers::pane;
use super::{watched, Window, QUIET_1836};
use crate::alerts::{problems, Part, ProblemLog};
use crate::audio::{AudioCue, CueTracker};
use crate::facts::Facts;
use crate::shell::{DockSide, OpenProblem, Screen, ShellState};

/// Twenty weeks without rivals, with every problem at home and abroad solved by hand.
static SOLVED: LazyLock<Snapshot> = LazyLock::new(|| {
    let mut snapshot = watched(World::new(Arc::clone(&QUIET_1836), 42), 140);
    for (measure, figure) in &mut snapshot.figures {
        match measure {
            Measure::DebtYears(_) | Measure::CongestionSurcharge(_) => figure.value = 0.0,
            Measure::StandardOfLiving(_) => figure.value = 10.0,
            Measure::Workers(_) | Measure::Materials(_) => figure.value = 1.0,
            Measure::PriceOverNormal(..) => figure.value = 0.0,
            Measure::Threat { .. } => figure.value = -1.0,
            _ => {}
        }
    }
    snapshot
});

fn facts(snapshot: &Snapshot) -> Facts<'_> {
    Facts {
        defs: &QUIET_1836,
        snapshot,
    }
}

fn set(snapshot: &mut Snapshot, measure: Measure, value: f64) {
    let figure = snapshot.figures.get_mut(&measure);
    figure.expect("it is projected").value = value;
}

/// The price rises of our markets, node by node and good by good.
fn rises() -> Vec<Measure> {
    let facts = facts(&SOLVED);
    let ours = SOLVED.markets.iter().filter(|row| facts.is_ours(row.node));
    ours.map(|row| Measure::PriceOverNormal(row.node, row.good))
        .collect()
}

fn cabinet(snapshot: Snapshot) -> Window {
    let shell = ShellState {
        docked: Some(Screen::Cabinet),
        dock_side: DockSide::Below,
        event_log_open: false,
        ..ShellState::default()
    };
    Window::new(snapshot, shell)
}

/// Whether these stand on F1 below each other, in this order.
fn in_order(window: &mut Window, texts: &[&str]) {
    let drawn = window.settled();
    let shown = pane(&drawn, Screen::Cabinet);
    let height = |text: &&str| {
        let mut found = shown.iter().filter(|shown| shown.text == **text);
        let first = found.next().unwrap_or_else(|| panic!("{text:?} is shown"));
        first.center.y
    };
    let heights: Vec<f32> = texts.iter().map(height).collect();
    assert!(heights.is_sorted_by(|a, b| a < b), "{texts:?}: {heights:?}");
}

#[test]
fn shortages_are_one_row_that_opens_to_goods_and_then_to_places() {
    // One good is short everywhere, by 60% and in the last place by 70%, and another one only in
    // the first place, but by 75%.
    let rises = rises();
    let Measure::PriceOverNormal(first, wide) = rises[0] else {
        panic!("these are prices");
    };
    let of_wide =
        |measure: &&Measure| matches!(measure, Measure::PriceOverNormal(_, good) if *good == wide);
    let everywhere: Vec<Measure> = rises.iter().filter(of_wide).copied().collect();
    let mut snapshot = SOLVED.clone();
    for measure in &everywhere {
        set(&mut snapshot, *measure, 0.6);
    }
    let Some(Measure::PriceOverNormal(last, _)) = everywhere.last() else {
        panic!("the good has a market");
    };
    set(&mut snapshot, *everywhere.last().expect("as above"), 0.7);
    set(&mut snapshot, rises[1], 0.75);
    let Measure::PriceOverNormal(_, narrow) = rises[1] else {
        panic!("these are prices");
    };

    let mut window = cabinet(snapshot);
    let good = |id| QUIET_1836.goods[id].name.as_str();
    let places = everywhere.len();
    assert!(places > 1);
    let extent = format!("{places} of {places} places");
    let drawn = window.settled();
    assert_eq!(drawn.alerts_on("F1 Cabinet"), Some(1));
    assert!(drawn.shows("2 goods"));
    assert!(drawn.shows(&format!("⏵ {}: {extent}", good(wide))));

    assert!(drawn.shows("Alert"));
    window.click("⏵ Shortage");
    let drawn = window.settled();
    assert!(drawn.shows("Good") && !drawn.shows("Alert"));
    let titles = [good(wide), good(narrow)].map(|name| format!("⏵ {name}"));
    in_order(&mut window, &[&titles[0], &titles[1]]);
    assert!(window.settled().shows(&extent));

    window.click(&titles[0]);
    let facts = window.facts();
    let subject = |node| facts.subject(crate::selection::Subject::Market(node, wide));
    let (worst, better) = (subject(*last), subject(first));
    in_order(&mut window, &[&worst, &better]);
    assert!(!window.settled().shows(&titles[1]));

    window.click("⏴ Shortage");
    assert!(window.settled().shows(&titles[1]));
    window.click("⏴ All alerts");
    assert!(window.settled().shows("⏵ Shortage"));
}

#[test]
fn hunger_is_told_in_people_and_the_largest_group_comes_first() {
    let mut snapshot = SOLVED.clone();
    let at_home: Vec<PopId> = {
        let facts = facts(&SOLVED);
        let pops = SOLVED.pops.ids();
        pops.filter(|pop| facts.is_ours(SOLVED.pops[*pop].node))
            .collect()
    };
    // Of 10,000 people, 3,500 go hungry. Neither the order of hunger nor its reverse is that of size.
    let player = facts(&SOLVED).player().expect("Britain is there");
    set(&mut snapshot, Measure::Population(player), 10_000.0);
    let [small, middle, large] = [at_home[0], at_home[1], at_home[2]];
    let groups = [
        (small, 500.0, 1.0),
        (middle, 1000.0, 4.0),
        (large, 2000.0, 3.0),
    ];
    for (pop, size, life) in groups {
        set(&mut snapshot, Measure::PopSize(pop), size);
        set(&mut snapshot, Measure::StandardOfLiving(pop), life);
    }
    let nodes = groups.map(|(pop, ..)| SOLVED.pops[pop].node);
    let places = match BTreeSet::from(nodes).len() {
        1 => "1 place".to_owned(),
        places => format!("{places} places"),
    };

    let found = problems(facts(&snapshot));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].extent, format!("3,500 people (35%) in {places}"));
    let order: Vec<_> = found[0].alerts.iter().map(|alert| alert.measure).collect();
    let expected = [large, middle, small].map(Measure::StandardOfLiving);
    assert_eq!(order, expected);
}

#[test]
fn idle_buildings_are_listed_by_type() {
    let mut snapshot = SOLVED.clone();
    let facts_before = facts(&SOLVED);
    let ours = SOLVED.buildings.ids();
    let ours: Vec<_> = ours
        .filter(|id| facts_before.is_ours(SOLVED.buildings[*id].node))
        .collect();
    let type_of = |id| SOLVED.buildings[id].building_type;
    // The type with the most buildings stands still, and one building of another type.
    let of_type = |id| ours.iter().filter(|other| type_of(**other) == id).count();
    let types: BTreeSet<_> = ours.iter().map(|id| type_of(*id)).collect();
    let common = types.iter().copied().max_by_key(|id| of_type(*id));
    let common = common.expect("there are buildings");
    let other = ours.iter().find(|id| type_of(**id) != common);
    let other = *other.expect("there are other buildings");
    assert!(of_type(common) > 1);
    for id in ours.iter().filter(|id| type_of(**id) == common) {
        set(&mut snapshot, Measure::Workers(*id), 0.0);
    }
    set(&mut snapshot, Measure::Workers(other), 0.0);

    let facts = facts(&snapshot);
    let found = problems(facts);
    let idle = of_type(common) + 1;
    assert_eq!(
        found[0].extent,
        format!("{idle} of {} buildings", ours.len())
    );
    let parts = found[0].parts(facts);
    let parts: Vec<_> = parts.map(|(part, alerts)| (part, alerts.len())).collect();
    let expected = [
        (Part::Building(common), of_type(common)),
        (Part::Building(type_of(other)), 1),
    ];
    assert_eq!(parts, expected);
}

/// The snapshot `days` later, with this many of our prices up by 60%.
fn later(days: u8, short: usize) -> Snapshot {
    let mut snapshot = SOLVED.clone();
    snapshot.days_elapsed += u64::from(days);
    snapshot.date = Date::new(1840, 1 + days / 28, 1 + days % 28).expect("a valid date");
    for measure in &rises()[..short] {
        set(&mut snapshot, *measure, 0.6);
    }
    snapshot
}

fn told(log: &ProblemLog) -> Vec<String> {
    let changes = log.changes();
    changes.iter().map(|change| change.text.clone()).collect()
}

#[test]
fn the_log_tells_when_a_problem_starts_and_when_it_has_stayed_away_for_four_weeks() {
    let mut log = ProblemLog::default();
    let mut look = |days, short| {
        log.observe(facts(&later(days, short)));
        told(&log)
    };
    assert_eq!(look(0, 0), [""; 0]);
    let started = "Shortage: 1 good.";
    assert_eq!(look(7, 1), [started]);
    // More of the same, and a break of three weeks, are nothing new.
    assert_eq!(look(14, 3), [started]);
    assert_eq!(look(35, 0), [started]);
    assert_eq!(look(36, 1), [started]);
    assert_eq!(look(63, 0), [started]);
    let over = "Shortage: over for four weeks.";
    assert_eq!(look(64, 0), [started, over]);
    assert_eq!(look(70, 1), [started, over, started]);
}

/// What is heard of these snapshots, one after the other, with the sound off for one of them.
fn heard(snapshots: &[Snapshot], muted: Option<usize>) -> Vec<Vec<AudioCue>> {
    let mut log = ProblemLog::default();
    let mut tracker = CueTracker::default();
    let snapshots = snapshots.iter().enumerate();
    let cues = snapshots.map(|(index, snapshot)| {
        log.observe(facts(snapshot));
        tracker.observe(facts(snapshot), log.started(), muted == Some(index))
    });
    cues.collect()
}

#[test]
fn an_alert_sounds_for_a_new_kind_of_problem_only() {
    let player = facts(&SOLVED).player().expect("Britain is there");
    let mut in_debt = later(21, 5);
    set(&mut in_debt, Measure::DebtYears(player), 500.0);
    let days = [
        later(0, 0),
        later(7, 1),
        later(14, 5),
        in_debt.clone(),
        in_debt,
    ];
    let alert = vec![AudioCue::Alert];
    let cues = heard(&days, None);
    assert_eq!(cues, [vec![], alert.clone(), vec![], alert.clone(), vec![]]);
    // Missed while muted, and not made up for later.
    let cues = heard(&days, Some(3));
    assert_eq!(cues, [vec![], alert, vec![], vec![], vec![]]);
}

#[test]
fn an_alert_in_the_log_opens_the_list_of_its_kind() {
    let mut window = cabinet(later(0, 1));
    window.shell.docked = None;
    window.shell.event_log_open = true;
    window.click("Shortage: 1 good.");
    assert_eq!(window.shell.docked, Some(Screen::Cabinet));
    let shortage = OpenProblem {
        kind: "Shortage",
        part: None,
    };
    assert_eq!(window.shell.groups.open_problem, Some(shortage));
    assert!(window.settled().shows("⏴ All alerts"));

    // Once it is solved, F1 goes back to all kinds.
    window.snapshot = SOLVED.clone();
    assert!(window.settled().shows("Nothing needs your attention."));
}
