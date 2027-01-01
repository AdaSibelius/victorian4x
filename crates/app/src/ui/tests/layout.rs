//! Everything on the screens can be read: no text covers another or is cut off.

use std::sync::Arc;

use defs::{
    Arm, CountryId, CrisisMeasure, Figure, FormationId, Measure, NodeId, ProjectId, SideRow,
    Snapshot, VoyageRow, WarId, WarPhase, WarRow, YardOrderRow,
};
use egui::Vec2;

use super::drawn::{Drawn, Text};
use super::earth_map::{EARTH_1836, EARTH_SNAPSHOT};
use super::ledgers::is_number;
use super::Window;
use crate::facts::Facts;
use crate::selection::Subject;
use crate::shell::{Screen, ShellState};
use crate::talks::DiplomacyPage;
use crate::ui::{use_theme, MIN_WINDOW_SIZE};

const BRITAIN: CountryId = CountryId(0);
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
    assert_apart(&panels(drawn, screen), name);
}

pub fn assert_apart(texts: &[&Text], name: &str) {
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
        // Also those with words, such as "3 of 20 links", but not the name in "4× Frigate".
        let has_number = text.text.starts_with(|first: char| first.is_ascii_digit());
        let has_number = has_number && !text.text.contains("× ");
        let is_whole = !text.is_shortened || !(has_number || is_number(text));
        assert!(is_whole, "{name}: {text:?}");
    }
}

/// The longest numbers of a year in which much goes wrong.
fn in_trouble() -> Snapshot {
    let mut snapshot = EARTH_SNAPSHOT.clone();
    for (measure, value) in [
        (Measure::Treasury(BRITAIN), -12_600_000.0),
        (Measure::WeekNet(BRITAIN), -113_000.0),
        (Measure::Bureaucracy(BRITAIN), -1_234.0),
        (Measure::ResearchPoints(BRITAIN), 125.0),
        (Measure::PriceIndex(BRITAIN), 1.11),
        (Measure::AverageStandardOfLiving(BRITAIN), 15.6),
        (Measure::NationalFreightLoad(BRITAIN), 0.995),
        (Measure::NationalReadiness(BRITAIN), 0.948),
        (Measure::Unrest(BRITAIN), 0.103),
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
    let others = ["M Map", "Game", "⌘K", "Watch list", "Inspector", "🔊"].map(str::to_owned);
    for name in screens.iter().chain(&others) {
        let apart = (row_of(name) - row_of("F1 Cabinet")).abs();
        assert!(apart < 3.0, "{name} is {apart} below the first button");
    }
    assert_nothing_covered(&drawn, None, "top bar");
    assert_nothing_cut_off(&drawn, None, "top bar");

    // Each of the two numbers of alerts can grow by a digit.
    let named = |name: &str| drawn.texts.iter().find(|it| it.text == name);
    let [last, next] = ["F11 Research", "Game"].map(|name| named(name).expect("a button").x);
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

/// A large country with ships and armies on order, in port, and on their way.
fn armed() -> Snapshot {
    let mut snapshot = EARTH_SNAPSHOT.clone();
    let facts = Facts {
        defs: &EARTH_1836,
        snapshot: &snapshot,
    };
    let forces = snapshot.formations.ids();
    let ours = forces.filter(|id| {
        let row = snapshot.formations[*id];
        row.country == BRITAIN && facts.design_arm(row.design) == Some(Arm::Ships)
    });
    let ours: Vec<FormationId> = ours.collect();
    let long = |id: &NodeId| facts.node(*id).len();
    let far = facts.our_nodes().max_by_key(long).expect("it has a place");
    let yards = snapshot.buildings.ids();
    let yard = yards.filter(|id| facts.is_yard(*id, Arm::Ships));
    let yard = yard.max_by_key(|id| long(&snapshot.buildings[*id].node));
    let yard = yard.expect("Britain builds ships");
    let design = snapshot.formations[ours[0]].design;
    let on_order = [0, 1].map(|place| YardOrderRow {
        id: ProjectId(900 + place),
        building: yard,
        node: facts.our_nodes().next().expect("as above"),
        design,
        count: 12,
        place,
    });
    let arrives = snapshot.days_elapsed + 21;
    snapshot.formations[ours[0]].voyage = Some(VoyageRow { to: far, arrives });
    snapshot.formations[ours[1]].node = far;
    snapshot.yard_orders = on_order.into();
    for (measure, value) in [
        (Measure::Range(ours[0]), 132_727.2),
        (Measure::Range(ours[1]), 132_727.2),
        (Measure::Power(ours[0]), 250.0),
        (Measure::Materials(on_order[0].id), 1.0),
        (Measure::Progress(on_order[0].id), 1.0),
    ] {
        let terms = Vec::new();
        snapshot.figures.insert(measure, Figure { value, terms });
    }
    snapshot
}

/// Six countries of the Earth at war with one.
fn great_war() -> Snapshot {
    let mut snapshot = EARTH_SNAPSHOT.clone();
    let countries = EARTH_1836.scenario.countries.ids();
    let others: Vec<_> = countries.filter(|id| *id != BRITAIN).take(6).collect();
    let side = |members| SideRow {
        members,
        claims: Vec::new(),
        called: Vec::new(),
        offer: None,
    };
    let leader = others[0];
    let war = snapshot.wars.push(WarRow {
        sides: [side(others), side(vec![BRITAIN])],
        phase: WarPhase::Fought { since: 0 },
        asked: Vec::new(),
    });
    for (measure, value) in [
        (Measure::WarScore { war, side: 0 }, -100.0),
        (
            Measure::Crisis(CrisisMeasure::Exhaustion { war, leader }),
            21.3,
        ),
    ] {
        let terms = Vec::new();
        snapshot.figures.insert(measure, Figure { value, terms });
    }
    snapshot
}

#[test]
fn a_side_with_many_members_leaves_room_for_its_numbers() {
    let shell = ShellState {
        docked: Some(Screen::Diplomacy),
        diplomacy_page: DiplomacyPage::Concert,
        ..ShellState::default()
    };
    for size in [USUAL, MIN_WINDOW_SIZE] {
        let mut window = on_earth(great_war(), size, shell.clone());
        let drawn = window.settled();
        assert_nothing_covered(&drawn, shell.docked, "Concert");
        assert_nothing_cut_off(&drawn, shell.docked, "Concert");
        assert!(drawn.shows("−100.0") && drawn.shows("21.3"));
        let members = window.snapshot.wars[WarId(0)].sides[0].members.clone();
        let names = members.iter().map(|id| window.facts().country(*id));
        let names: Vec<_> = names.collect();
        assert!(drawn.shows(&format!("{} and 5 others", names[0])));

        // Each member is named, and opens in the Inspector.
        let title = drawn.position(&format!("{} and 5 others", names[0]));
        let row = drawn.texts.iter().filter(|it| it.text == names[5]);
        let row = row.min_by(|a, b| {
            let far = |it: &Text| (it.center.y - title.y).abs() + (it.center.x - title.x).abs();
            far(a).total_cmp(&far(b))
        });
        window.click_at(row.expect("the last of them").center);
        let chosen = window.shell.selection.expect("it was clicked");
        assert_eq!(chosen.subject, Subject::Country(members[5]));
    }
}

/// Components wait for discoveries with long names, and the fleets have ten columns.
#[test]
fn designs_yards_and_fleets_stand_apart_and_fit_the_usual_window() {
    let shell = ShellState {
        docked: Some(Screen::Forces),
        ..ShellState::default()
    };
    for size in [USUAL, MIN_WINDOW_SIZE] {
        let mut window = on_earth(armed(), size, shell.clone());
        for arm in [Arm::Ships, Arm::Armies] {
            window.shell.designer.set_arm(arm);
            let drawn = window.settled();
            assert_nothing_covered(&drawn, shell.docked, "F9");
            if size == USUAL {
                assert_nothing_cut_off(&drawn, shell.docked, "F9");
                assert!(drawn.shows("Range") && drawn.shows("132,727"));
            }
            assert!(drawn.shows("Cancel"), "{arm:?} at {size}");
        }
    }
}
