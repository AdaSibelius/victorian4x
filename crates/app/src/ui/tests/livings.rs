//! What everyone lives on, projects that owners pay for, and a campaign with another player.

use super::{Drawn, Window, CAMPAIGN, CHANNEL_1836};
use crate::shell::{DockSide, Screen, ShellState};
use crate::ui::tests::watched;
use defs::{CountryId, Defs, Livelihood, Measure};
use sim::World;
use std::sync::Arc;

fn docked(screen: Screen) -> ShellState {
    ShellState {
        docked: Some(screen),
        dock_side: DockSide::Below,
        event_log_open: false,
        ..ShellState::default()
    }
}

#[test]
fn the_population_ledger_says_what_everyone_lives_on() {
    let mut window = Window::new(CAMPAIGN.clone(), docked(Screen::Population));
    let drawn = window.settled();
    for label in [
        "Jobs",
        "Officials",
        "Soldiers",
        "Service",
        "Own plot",
        "Property",
    ] {
        assert!(drawn.shows(label), "{label}");
    }
    let player = window.facts().player().expect("Britain is played");
    let of = |measure| window.facts().figure(measure).expect("shown").value;
    let livings = Livelihood::ALL.map(|living| of(Measure::LivingBy(player, living)));
    let without = of(Measure::NationalUnemployment(player));
    let all = livings.iter().sum::<f64>() + without;
    assert!((all - 1.0).abs() < 1e-6, "{livings:?} and {without}");
}

#[test]
fn a_project_that_owners_pay_for_says_so() {
    let mut window = Window::new(CAMPAIGN.clone(), docked(Screen::Production));
    let shows_owners = |drawn: &Drawn| {
        let mut texts = drawn.texts.iter();
        texts.any(|text| text.text.ends_with(", by owners"))
    };
    for project in &mut window.snapshot.projects {
        project.is_private = false;
    }
    assert!(!shows_owners(&window.settled()));
    let player = window.facts().player();
    let ours = |id: defs::NodeId| CHANNEL_1836.scenario.nodes[id].control;
    let project = window.snapshot.projects.iter_mut().find(|project| {
        player.is_some_and(|player| ours(project.node) == defs::Control::Country(player))
    });
    project.expect("something is built in Britain").is_private = true;
    assert!(shows_owners(&window.settled()));
}

#[test]
fn whoever_is_played_is_ours_on_every_screen() {
    let mut defs = Defs::clone(&CHANNEL_1836);
    defs.scenario.choose_player("france").expect("it is there");
    let defs = Arc::new(defs);
    let snapshot = watched(World::new(Arc::clone(&defs), 42), 40);
    let mut window = Window {
        defs,
        ..Window::new(snapshot, docked(Screen::Diplomacy))
    };
    assert_eq!(window.facts().player(), Some(CountryId(1)));
    // The first of the others.
    assert!(window.settled().shows("Britain: Treaties"));
}

#[test]
fn a_campaign_that_nobody_plays_can_be_watched_on_every_screen() {
    let mut defs = Defs::clone(&CHANNEL_1836);
    defs.scenario
        .choose_player("nobody")
        .expect("it is a choice");
    let defs = Arc::new(defs);
    let snapshot = watched(World::new(Arc::clone(&defs), 42), 40);
    for screen in Screen::ALL {
        let mut window = Window {
            defs: Arc::clone(&defs),
            ..Window::new(snapshot.clone(), docked(screen))
        };
        assert_eq!(window.facts().player(), None);
        assert!(!window.settled().texts.is_empty(), "{screen:?}");
    }
}
