//! Missions on F9, and what a trade pact does to the tariffs on F8.

use defs::{DesignId, GoodId, Mission, Pact, TreatyId, WorldCommand};
use sim::World;

use super::super::forces::{building_at, sailing_frigate};
use super::super::{watched, Window, CHANNEL_1836};
use super::{ordered, run_until, BRITAIN, FRANCE};
use crate::shell::{Screen, ShellState};

#[test]
fn a_fleet_gets_its_mission_on_f9() {
    let mut world = World::new(CHANNEL_1836.clone(), 42);
    let country = BRITAIN;
    let parts = sailing_frigate();
    world
        .submit(WorldCommand::SaveDesign { country, parts })
        .expect("the frigate is sound");
    world.tick_day();
    let order = WorldCommand::OrderUnits {
        country,
        building: building_at(&world, "london", "shipyard"),
        design: DesignId(0),
        count: 1,
    };
    world.submit(order).expect("London has a shipyard");
    let ours = |world: &World| {
        let countries = &world.state().forces.formations.country;
        countries.ids().find(|id| countries[*id] == BRITAIN)
    };
    run_until(&mut world, |world| ours(world).is_some());
    let fleet = ours(&world).expect("it was just launched");
    let shell = ShellState {
        docked: Some(Screen::Forces),
        event_log_open: false,
        ..ShellState::default()
    };
    let mut window = Window::new(watched(world, 1), shell);
    window.click("None");
    let lanes = window.defs.scenario.links.ids();
    let lanes = lanes.map(Mission::SeaLane);
    let named = |window: &Window, mission| window.facts().mission(mission, BRITAIN);
    let drawn = window.settled();
    let mission = lanes
        .into_iter()
        .find(|mission| drawn.shows(&named(&window, *mission)))
        .expect("the menu lists sea lanes");
    let label = named(&window, mission);
    let set = WorldCommand::SetMission {
        country,
        formation: fleet,
        mission: Some(mission),
    };
    assert_eq!(window.click(&label), ordered(set));
}

#[test]
fn a_tariff_shows_what_the_player_set_and_not_what_a_pact_leaves_of_it() {
    let mut world = World::new(CHANNEL_1836.clone(), 42);
    let good = GoodId(0);
    let (country, partner, pact) = (BRITAIN, FRANCE, Pact::Trade);
    let tariff = WorldCommand::SetTariff {
        country,
        partner,
        good,
        permille: 123,
    };
    world.submit(tariff).expect("the law allows 12.3%");
    let propose = WorldCommand::ProposePact {
        country,
        partner,
        pact,
    };
    world.submit(propose).expect("nothing is signed yet");
    run_until(&mut world, |world| {
        world.state().diplomacy.pact(BRITAIN, FRANCE, pact) == Some(TreatyId(0))
    });
    let shell = ShellState {
        docked: Some(Screen::Treasury),
        event_log_open: false,
        ..ShellState::default()
    };
    let mut window = Window::new(watched(world, 1), shell).tall();
    assert!(window.settled().shows("12.3%"));
}
