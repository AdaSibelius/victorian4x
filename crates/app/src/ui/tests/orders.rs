//! Controls change the world only through the command channel.

use defs::{
    BuildingTypeId, Command, CountryId, LinkPriority, Measure, NodeId, ProjectId, WorldCommand,
};
use egui::{Event, Modifiers};

use super::{campaign, Drawn, Window, CAMPAIGN};
use crate::selection::{Selection, Subject};
use crate::shell::{Screen, ShellState};

const BRITAIN: CountryId = CountryId(0);
const LONDON: NodeId = NodeId(0);

fn inspecting(subject: Subject) -> Window {
    let mut shell = ShellState::default();
    shell.select(Selection::from(subject));
    Window::new(CAMPAIGN.clone(), shell)
}

/// Click a menu, then one of its entries.
fn choose(window: &mut Window, menu: &str, entry: &str) -> Vec<Command> {
    let opened = window.click(menu);
    assert!(opened.is_empty(), "opening a menu orders nothing");
    window.click(entry)
}

#[test]
fn a_building_can_be_expanded_and_switched_to_a_known_method() {
    let window = inspecting(Subject::Node(LONDON));
    let facts = window.facts();
    let mut candidates = facts.snapshot.buildings.ids().filter_map(|id| {
        let row = facts.snapshot.buildings[id];
        let methods = &facts.defs.buildings[row.building_type].methods;
        let mut others = methods.iter().filter(|method| **method != row.method);
        let other = others.find(|method| facts.missing_tech(**method).is_none())?;
        facts.is_ours(row.node).then_some((id, row, *other))
    });
    let (id, row, other) = candidates.next().expect("Britain can modernize something");
    let name = |method| facts.defs.methods[method].name.clone();
    let (now, other_name) = (name(row.method), name(other));

    let mut window = inspecting(Subject::Building(id));
    let build = WorldCommand::Build {
        country: BRITAIN,
        node: row.node,
        building: row.building_type,
    };
    assert_eq!(window.click("Expand"), [Command::World(build)]);
    let switch = WorldCommand::SetMethod {
        country: BRITAIN,
        building: id,
        method: other,
    };
    let sent = choose(&mut window, &now, &other_name);
    assert_eq!(sent, [Command::World(switch)]);
    window.snapshot.waiting = vec![switch];
    assert!(window.look_away().shows(&format!("→ {other_name}")));
}

#[test]
fn foreign_buildings_offer_no_orders() {
    let snapshot = &*CAMPAIGN;
    let mut buildings = snapshot.buildings.ids();
    let foreign = buildings.find(|id| {
        let owner = snapshot.owners[snapshot.buildings[*id].node];
        owner.is_some_and(|owner| owner != BRITAIN)
    });
    let foreign = foreign.expect("France and Prussia have buildings");
    assert!(!inspecting(Subject::Building(foreign))
        .settled()
        .shows("Expand"));
}

#[test]
fn a_new_building_is_ordered_from_a_menu_of_nodes() {
    let mut window = inspecting(Subject::Node(LONDON));
    let farm = window.defs.buildings[BuildingTypeId(0)].name.clone();
    let build = WorldCommand::Build {
        country: BRITAIN,
        node: LONDON,
        building: BuildingTypeId(0),
    };
    let sent = choose(&mut window, "Construct here…", &farm);
    assert_eq!(sent, [Command::World(build)]);
}

#[test]
fn projects_can_be_moved_and_cancelled_from_the_queue() {
    let build = |building| WorldCommand::Build {
        country: BRITAIN,
        node: LONDON,
        building: BuildingTypeId(building),
    };
    // Four levels of the same building outlast twenty weeks.
    let snapshot = campaign(&[build(0), build(0), build(0), build(0), build(0), build(0)]);
    let queue: Vec<ProjectId> = snapshot.projects.iter().map(|row| row.id).collect();
    assert!(queue.len() >= 2, "{queue:?}");
    let shell = ShellState {
        docked: Some(Screen::Production),
        ..ShellState::default()
    };
    let mut window = Window::new(snapshot, shell);
    let drawn = window.settled();

    let move_to = |project, place| WorldCommand::MoveProject {
        country: BRITAIN,
        project,
        place,
    };
    let cancel = WorldCommand::CancelProject {
        country: BRITAIN,
        project: queue[0],
    };
    let cases = [
        ("⏷", 0, move_to(queue[0], 1)),
        ("⏶", 1, move_to(queue[1], 0)),
        ("Cancel", 0, cancel),
    ];
    for (label, row, expected) in cases {
        let sent = window.click_at(nth_from_top(&drawn, label, row));
        assert_eq!(sent, [Command::World(expected)], "{label}");
    }

    window.snapshot.waiting = vec![move_to(queue[1], 0), cancel];
    let drawn = window.settled();
    assert!(drawn.shows("Moves to place 1") && drawn.shows("Cancelled"));
}

fn nth_from_top(drawn: &Drawn, label: &str, index: usize) -> egui::Pos2 {
    let texts = drawn.texts.iter().filter(|text| text.text == label);
    let mut found: Vec<_> = texts.map(|text| text.center).collect();
    found.sort_by(|a, b| a.y.total_cmp(&b.y));
    found[index]
}

#[test]
fn an_order_and_a_refusal_are_reported_without_moving_the_buttons() {
    let shell = ShellState {
        docked: Some(Screen::Production),
        ..ShellState::default()
    };
    let mut window = Window::new(CAMPAIGN.clone(), shell);
    let before = nth_from_top(&window.settled(), "Expand", 0);
    window.snapshot.waiting = vec![WorldCommand::SetIncomeTax {
        country: BRITAIN,
        permille: 100,
    }];
    let drawn = window.settled();
    assert!(drawn.shows("Orders for the next day: 1"));
    assert_eq!(nth_from_top(&drawn, "Expand", 0), before);
    window.snapshot.refusal = Some("no".to_owned());
    let drawn = window.settled();
    assert!(drawn.shows("Refused: no"));
    assert_eq!(nth_from_top(&drawn, "Expand", 0), before);
}

#[test]
fn a_link_can_be_upgraded_and_given_a_priority() {
    let snapshot = &*CAMPAIGN;
    let link = snapshot.links.ids().next().expect("there are links");
    let mut window = inspecting(Subject::Link(link));
    let def = window.defs.scenario.links[link].clone();
    assert!(window.facts().is_ours(def.from));
    let entry = format!("Build at {}", window.facts().node(def.from));
    let upgrade = WorldCommand::UpgradeLink {
        country: BRITAIN,
        node: def.from,
        link,
    };
    let sent = choose(&mut window, "Upgrade", &entry);
    assert_eq!(sent, [Command::World(upgrade)]);
    let priority = WorldCommand::SetLinkPriority {
        country: BRITAIN,
        link,
        priority: LinkPriority::Materials,
    };
    let sent = choose(&mut window, "Profit", "Materials");
    assert_eq!(sent, [Command::World(priority)]);
}

#[test]
fn dragging_the_income_tax_gives_one_order_when_let_go() {
    let mut window = inspecting(Subject::Country(BRITAIN));
    let rate = window.facts().value(Measure::IncomeTax(BRITAIN));
    let before = (rate.expect("Britain taxes incomes") * 1000.0).round() as u16;
    let drawn = window.settled();
    let label = drawn.position("Set income tax");
    let field = drawn.texts.iter().filter(|text| text.text.ends_with('%'));
    let field = field.map(|text| text.center);
    let start = field.min_by(|a, b| a.distance(label).total_cmp(&b.distance(label)));
    let start = start.expect("a field beside the label");

    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let mut events = vec![Event::PointerMoved(start), button(start, true)];
    let steps = (1..=10).map(|step| start + egui::vec2(5.0 * step as f32, 0.0));
    events.extend(steps.map(Event::PointerMoved));
    let mut dragging: Vec<Command> = Vec::new();
    for event in events {
        dragging.extend(window.frame(vec![event]).commands);
    }
    assert!(dragging.is_empty(), "{dragging:?}");
    let end = start + egui::vec2(50.0, 0.0);
    let sent = window.frame(vec![button(end, false)]).commands;
    let [Command::World(WorldCommand::SetIncomeTax { country, permille })] = sent[..] else {
        panic!("one tax order, not {sent:?}");
    };
    assert_eq!(country, BRITAIN);
    assert!(permille > before, "{permille} after {before}");
    assert!(window.settled().commands.is_empty(), "nothing more follows");
}
