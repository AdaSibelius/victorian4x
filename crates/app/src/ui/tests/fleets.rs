//! The table of our fleets and armies on F9.

use defs::{CountryId, DesignId, FormationId, Measure, NodeId, WorldCommand};
use sim::World;

use super::forces::{building_at, sailing_frigate};
use super::{watched, Window, CHANNEL_1836, QUIET_1836};
use crate::shell::{Screen, ShellState};

const BRITAIN: CountryId = CountryId(0);

#[test]
fn a_fleet_shows_its_first_order_to_move_and_the_store_that_runs_out() {
    let mut world = World::new(QUIET_1836.clone(), 42);
    world
        .submit(WorldCommand::SaveDesign {
            country: BRITAIN,
            parts: sailing_frigate(),
        })
        .unwrap();
    world.tick_day();
    let liverpool_yard = building_at(&world, "liverpool", "shipyard");
    world
        .submit(WorldCommand::OrderUnits {
            country: BRITAIN,
            building: liverpool_yard,
            design: DesignId(0),
            count: 1,
        })
        .unwrap();
    while world.state().forces.formations.node.is_empty() {
        world.tick_day();
    }
    let snap = watched(world, 14);
    let fleet = FormationId(0);
    assert!(snap
        .figures
        .contains_key(&Measure::NationalReadiness(BRITAIN)));

    let shell = ShellState {
        docked: Some(Screen::Forces),
        ..ShellState::default()
    };
    let mut window = Window::new(snap, shell);
    let drawn = window.settled();
    assert!(drawn.shows("Readiness"));
    assert!(drawn.shows("Fleet 1"));
    // A fleet can patrol any sea lane, and nothing binds it to one yet.
    let missions = drawn.texts.iter().filter(|text| text.text == "None");
    assert_eq!(missions.count(), 1);

    // Simulate two MoveFormation commands for the same formation on the same day:
    // the first (London) takes effect, the second (Manchester) is ignored by sim.
    let london = NodeId(0);
    let manchester = NodeId(1);
    window.snapshot.waiting = vec![
        WorldCommand::MoveFormation {
            country: BRITAIN,
            formation: fleet,
            node: london,
        },
        WorldCommand::MoveFormation {
            country: BRITAIN,
            formation: fleet,
            node: manchester,
        },
    ];
    assert_eq!(window.facts().pending_move(fleet), Some(london));
    let drawn = window.settled();
    assert!(drawn.shows("→ London"));
    assert!(!drawn.shows("→ Manchester"));
    assert!(!drawn.shows("Move to…"));

    // Stores last four weeks, so a fifth of them is used up within the next one.
    let grain = CHANNEL_1836.goods.ids();
    let grain = grain.filter(|id| CHANNEL_1836.goods[*id].key == "grain");
    let store = Measure::Stores(fleet, grain.last().expect("there is grain"));
    let warning = window.ctx.style().visuals.warn_fg_color;
    for (share, text, warns) in [(0.2, "Grain 20.0%", true), (0.3, "Grain 30.0%", false)] {
        let figure = window.snapshot.figures.get_mut(&store);
        figure.expect("a fleet eats").value = share;
        let drawn = window.settled();
        let shown = drawn.texts.iter().find(|it| it.text == text);
        assert_eq!(shown.expect(text).color == warning, warns, "{text}");
    }
}
