//! Schematic map rendering, 6 lenses (normal/empty/extreme), pan/zoom, and cross-highlighting.

use defs::{CountryId, GoodId, LinkId, Measure, NodeId};
use egui::{Event, Modifiers, Pos2, Rect};

use super::{Window, CAMPAIGN};
use crate::selection::Subject;
use crate::shell::{DockSide, MapLens, Screen, ShellState};
use crate::ui::map::{geometry, legend, lenses};

const LONDON: NodeId = NodeId(0);
const PARIS: NodeId = NodeId(4);
const GRAIN: GoodId = GoodId(0);

#[test]
fn all_six_lenses_render_with_legends_on_scenario_and_empty_worlds() {
    for lens in MapLens::ALL {
        let shell = ShellState {
            lens,
            event_log_open: false,
            ..ShellState::default()
        };
        let mut live = Window::new(CAMPAIGN.clone(), shell.clone());
        let drawn = live.settled();
        let report = legend::lens_report(live.facts(), lens, None);
        assert!(drawn.shows(&report.title), "{lens:?}: missing legend title");
        assert!(drawn.shows("London"), "{lens:?}: scenario node missing");
        assert!(
            drawn.shows("West African Coast"),
            "{lens:?}: frontier missing"
        );

        let mut empty = Window::small(shell, 0);
        let empty_drawn = empty.settled();
        assert!(
            empty_drawn.shows("No map nodes in this scenario."),
            "{lens:?}: empty state missing"
        );
    }
}

#[test]
fn all_six_lenses_handle_extreme_and_non_finite_figures_cleanly() {
    let mut snapshot = CAMPAIGN.clone();
    for (measure, figure) in &mut snapshot.figures {
        figure.value = match measure {
            Measure::PriceOverBase(NodeId(0), _) => f64::NAN,
            Measure::PriceOverBase(NodeId(1), _) => f64::INFINITY,
            Measure::PriceOverBase(NodeId(2), _) => -50.0,
            Measure::PriceOverBase(..) => 12.5,
            Measure::NodeStandardOfLiving(NodeId(0)) => f64::NAN,
            Measure::NodeStandardOfLiving(NodeId(1)) => 999.0,
            Measure::NodeStandardOfLiving(..) => -5.0,
            Measure::LinkLoad(LinkId(0)) => f64::NAN,
            Measure::LinkLoad(LinkId(1)) => 4.5,
            Measure::LinkLoad(..) => -0.5,
            _ => figure.value,
        };
    }
    for lens in MapLens::ALL {
        let shell = ShellState {
            lens,
            event_log_open: false,
            ..ShellState::default()
        };
        let mut window = Window::new(snapshot.clone(), shell);
        let drawn = window.settled();
        assert!(drawn.shows("London"), "{lens:?}: extreme values broke draw");
    }
}

#[test]
fn clicking_nodes_in_data_lenses_opens_their_measure_derivations() {
    let cases = [
        (MapLens::Political, None),
        (MapLens::Price, Some(Measure::Price(LONDON, GRAIN))),
        (
            MapLens::StandardOfLiving,
            Some(Measure::NodeStandardOfLiving(LONDON)),
        ),
    ];
    for (lens, expected_measure) in cases {
        let shell = ShellState {
            lens,
            event_log_open: false,
            ..ShellState::default()
        };
        let mut window = Window::new(CAMPAIGN.clone(), shell);
        window.settled();
        let pos = node_screen_pos(&window, LONDON);
        window.click_at(pos);
        let chosen = window.shell.selection.expect("clicking London selects it");
        assert!(window.shell.inspector_open);
        assert_eq!(chosen.measure, expected_measure, "{lens:?}");
        if let Some(measure) = expected_measure {
            let figure = window.facts().figure(measure).expect("measure exists");
            let total: f64 = figure.terms.iter().map(|term| term.amount).sum();
            assert!((total - figure.value).abs() < 0.01, "{measure:?}");
        }
    }

    // Shortage lens opens the worst good's PriceOverBase derivation for London.
    let mut window = Window::new(
        CAMPAIGN.clone(),
        ShellState {
            lens: MapLens::Shortage,
            event_log_open: false,
            ..ShellState::default()
        },
    );
    window.settled();
    let (worst_good, _) = lenses::worst_shortage(window.facts(), LONDON).expect("London has goods");
    let pos = node_screen_pos(&window, LONDON);
    window.click_at(pos);
    assert_eq!(
        window.shell.selection,
        Some(Measure::PriceOverBase(LONDON, worst_good).into())
    );
}

#[test]
fn clicking_a_link_in_freight_lens_opens_link_load_derivation() {
    let mut window = Window::new(
        CAMPAIGN.clone(),
        ShellState {
            lens: MapLens::FreightLoad,
            event_log_open: false,
            ..ShellState::default()
        },
    );
    window.settled();
    // Pick a long sea lane whose midpoint is well clear of any node marker.
    let link = window
        .defs
        .scenario
        .links
        .ids()
        .find(|id| {
            let def = &window.defs.scenario.links[*id];
            def.distance_km > 4000.0
        })
        .expect("frontier sea lane exists");
    let map_rect = map_rect(&window);
    let slots = geometry::parallel_slots(window.facts());
    let def = &window.defs.scenario.links[link];
    let p0 = geometry::world_to_screen(
        window.defs.scenario.nodes[def.from].position,
        window.shell.map_camera,
        map_rect,
    );
    let p1 = geometry::world_to_screen(
        window.defs.scenario.nodes[def.to].position,
        window.shell.map_camera,
        map_rect,
    );
    let ctrl = geometry::curve_control(p0, p1, slots[&link]);
    let mid = geometry::eval_quad(p0, ctrl, p1, 0.5);
    window.click_at(mid);
    assert_eq!(window.shell.selection, Some(Measure::LinkLoad(link).into()));
}

#[test]
fn cross_highlighting_connects_map_and_docked_tables_bidirectionally() {
    let mut window = Window::new(
        CAMPAIGN.clone(),
        ShellState {
            docked: Some(Screen::Markets),
            dock_side: DockSide::Below,
            event_log_open: false,
            ..ShellState::default()
        },
    );
    window.settled();
    let facts = window.facts();
    let london_market = Subject::Market(LONDON, GRAIN);
    let paris_market = Subject::Market(PARIS, GRAIN);

    // Selecting a market row highlights its node on the map.
    assert!(london_market.highlights_node(facts, LONDON));
    assert!(!london_market.highlights_node(facts, PARIS));

    // Selecting London on the map highlights London's rows in Markets/Production/Logistics/Pops.
    let london_node = Subject::Node(LONDON);
    assert!(london_node.matches_row(facts, london_market));
    assert!(!london_node.matches_row(facts, paris_market));

    // Selecting a link highlights both endpoint nodes and the link itself.
    let link = LinkId(0);
    let def = &window.defs.scenario.links[link];
    assert!(Subject::Link(link).highlights_link(facts, link));
    assert!(Subject::Link(link).highlights_node(facts, def.from));
    assert!(Subject::Link(link).highlights_node(facts, def.to));

    // Selecting a country highlights its owned nodes only.
    assert!(Subject::Country(CountryId(0)).highlights_node(facts, LONDON));
    assert!(!Subject::Country(CountryId(0)).highlights_node(facts, PARIS));
}

#[test]
fn map_zoom_pan_and_fit_controls_move_camera_cleanly() {
    let mut window = Window::new(
        CAMPAIGN.clone(),
        ShellState {
            event_log_open: false,
            ..ShellState::default()
        },
    );
    window.settled();
    let initial = window.shell.map_camera;
    assert!(initial.fitted);

    window.click("+");
    assert!(window.shell.map_camera.zoom > initial.zoom);

    window.click("−");
    window.click("−");
    assert!(window.shell.map_camera.zoom < initial.zoom);

    // Drag across empty canvas space to pan camera.
    let start = Pos2::new(window.size.x * 0.5, window.size.y * 0.5);
    let before_pan = window.shell.map_camera.center;
    window.frame(vec![Event::PointerMoved(start)]);
    window.frame(vec![Event::PointerButton {
        pos: start,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    }]);
    window.frame(vec![Event::PointerMoved(start + egui::vec2(80.0, 40.0))]);
    window.frame(vec![Event::PointerButton {
        pos: start + egui::vec2(80.0, 40.0),
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    }]);
    assert_ne!(window.shell.map_camera.center, before_pan);

    window.click("Fit");
    assert!((window.shell.map_camera.zoom - initial.zoom).abs() < 0.05);
    assert!(window.shell.map_camera.center.distance(initial.center) < 0.5);
}

#[test]
fn military_lens_reports_empty_fronts_honestly_and_highlights_infrastructure() {
    let window = Window::new(CAMPAIGN.clone(), ShellState::default());
    let report = legend::lens_report(window.facts(), MapLens::Military, None);
    assert!(report
        .status
        .as_deref()
        .is_some_and(|s| s.contains("No active fronts")));
    let london = lenses::node_visual(window.facts(), MapLens::Military, None, LONDON);
    let badge = london.badge.expect("London has Arsenal/Shipyard/Port");
    assert!(badge.contains("Arsenal") && badge.contains("Shipyard") && badge.contains("Port"));
}

fn map_rect(window: &Window) -> Rect {
    let top_height = 68.0;
    Rect::from_min_max(
        Pos2::new(0.0, top_height),
        Pos2::new(window.size.x, window.size.y),
    )
}

fn node_screen_pos(window: &Window, node: NodeId) -> Pos2 {
    let drawn = Window {
        ctx: window.ctx.clone(),
        size: window.size,
        shell: window.shell.clone(),
        defs: window.defs.clone(),
        snapshot: window.snapshot.clone(),
    };
    let rect = drawn.ctx.available_rect();
    geometry::world_to_screen(
        window.defs.scenario.nodes[node].position,
        window.shell.map_camera,
        rect,
    )
}
