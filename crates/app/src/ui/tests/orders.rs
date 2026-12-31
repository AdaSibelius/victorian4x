//! Controls change the world only through the command channel.

use defs::{
    BuildingTypeId, Command, CountryId, LinkPriority, Measure, NodeId, ProjectId, Rate,
    WorldCommand,
};

use super::{campaign, Drawn, Window, CAMPAIGN};
use crate::selection::{Selection, Subject};
use crate::shell::{Groups, Screen, ShellState};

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
        groups: Groups::flat(),
        ..ShellState::default()
    };
    let mut window = Window::new(CAMPAIGN.clone(), shell);
    let before = nth_from_top(&window.settled(), "Expand", 0);
    window.snapshot.waiting = vec![WorldCommand::SetRate {
        country: BRITAIN,
        rate: Rate::IncomeTax,
        thousandths: 100,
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
    let rate = window
        .facts()
        .value(Measure::Rate(BRITAIN, Rate::IncomeTax));
    let before = (rate.expect("Britain taxes incomes") * 1000.0).round() as i16;
    let drawn = window.settled();
    let label = drawn.position("Set income tax");
    let field = drawn.texts.iter().filter(|text| text.text.ends_with('%'));
    let field = field.map(|text| text.center);
    let start = field.min_by(|a, b| a.distance(label).total_cmp(&b.distance(label)));
    let start = start.expect("a field beside the label");

    let [dragging, sent] = window.drag(start, 50);
    assert!(dragging.is_empty(), "{dragging:?}");
    let [Command::World(WorldCommand::SetRate {
        country: BRITAIN,
        rate: Rate::IncomeTax,
        thousandths,
    })] = sent[..]
    else {
        panic!("one tax order, not {sent:?}");
    };
    assert!(thousandths > before, "{thousandths} after {before}");
    assert!(window.settled().commands.is_empty(), "nothing more follows");
}

#[test]
fn a_tariff_is_charged_on_the_good_and_partner_of_its_row() {
    let shell = ShellState {
        docked: Some(Screen::Treasury),
        ..ShellState::default()
    };
    let mut window = Window::new(CAMPAIGN.clone(), shell).tall();
    let drawn = window.settled();
    let near = |a: f32, b: f32| (a - b).abs() < 8.0;
    let prussia = window.defs.scenario.countries.ids().nth(2);
    let prussia = prussia.expect("the third country is Prussia");
    let partner = window.facts().country(prussia);
    let coal = window
        .defs
        .goods
        .ids()
        .nth(1)
        .expect("the second good is coal");
    let on_row = |text: &str, y| {
        drawn
            .texts
            .iter()
            .any(|t| t.text == text && near(t.center.y, y))
    };
    let good = window.facts().good(coal);
    let column = drawn.position("Change to").x;
    let field = drawn.texts.iter().find(|text| {
        let y = text.center.y;
        text.text == "10.0%"
            && near(text.center.x, column - 8.0)
            && on_row(good, y)
            && on_row(partner, y)
    });
    let start = field.expect("a field in the row of Prussian coal").center;

    let [dragging, sent] = window.drag(start, 50);
    assert!(dragging.is_empty(), "{dragging:?}");
    // A point is a tenth of a percent. The first five only start the drag, so the other 45 raise
    // the starting 10% to 14.5%.
    let expected = WorldCommand::SetTariff {
        country: BRITAIN,
        partner: prussia,
        good: coal,
        permille: 145,
    };
    assert_eq!(sent, [Command::World(expected)]);
}
