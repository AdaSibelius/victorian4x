//! What everyone lives on, projects that owners pay for, and a campaign with another player.

use super::{Drawn, Window, CAMPAIGN, CHANNEL_1836};
use crate::facts::numbers::rounded;
use crate::shell::{DockSide, Groups, Screen, ShellState};
use crate::ui::tests::watched;
use defs::{CountryId, Defs, Livelihood, Measure, WorldCommand};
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
        "Transport",
        "Building",
        "Officials, teachers, clergy",
        "Soldiers",
        "Service",
        "Rented plot",
        "Property",
    ] {
        assert!(drawn.shows(label), "{label}");
    }
    // Nobody in Britain lives on such terms.
    for label in ["Own plot", "Serfs", "Enslaved"] {
        assert!(!drawn.shows(label), "{label}");
    }
    let player = window.facts().player().expect("Britain is played");
    let of = |measure| window.facts().figure(measure).expect("shown").value;
    let livings = Livelihood::ALL.map(|living| of(Measure::LivingBy(player, living)));
    let without = of(Measure::NationalUnemployment(player));
    let all = livings.iter().sum::<f64>() + without;
    assert!((all - 1.0).abs() < 1e-6, "{livings:?} and {without}");
}

/// Work is counted at the first market, a week into the campaign.
#[test]
fn nobody_is_called_without_a_living_before_the_first_market() {
    let start = World::new(Arc::clone(&CHANNEL_1836), 42);
    let show = |days, screen| {
        let mut shell = docked(screen);
        shell.groups = Groups::flat();
        Window::new(watched(start.clone(), days), shell)
    };
    let player = CHANNEL_1836.scenario.player.expect("Britain is played");
    let without = Measure::NationalUnemployment(player);
    for screen in [Screen::Cabinet, Screen::Population] {
        for days in [0, 6] {
            let mut window = show(days, screen);
            let value = window.facts().value(without).expect("Britain is played");
            assert!(value > 0.9, "nobody has worked yet");
            let drawn = window.settled();
            assert!(!drawn.shows(&rounded(without, value)), "{screen:?}");
            // The label at the top on both screens, and the column of the table on F6.
            let labels = drawn.texts.iter().filter(|text| text.text == "No living");
            let lowest = labels.max_by(|a, b| a.center.y.total_cmp(&b.center.y));
            let lowest = lowest.expect("both screens have it");
            let column = drawn.texts.iter().filter(|text| {
                let is_below = text.center.y > lowest.center.y + 5.0;
                is_below && lowest.x.contains(text.x.max - 1.0)
            });
            let cells: Vec<_> = column.map(|text| text.text.as_str()).collect();
            assert_eq!(cells.first(), Some(&"–"), "{screen:?}");
            let is_table = screen == Screen::Population;
            assert!(
                !is_table || cells.iter().all(|cell| *cell == "–"),
                "{cells:?}"
            );
        }
        let mut window = show(7, screen);
        let value = window.facts().value(without).expect("Britain is played");
        assert!(
            window.settled().shows(&rounded(without, value)),
            "{screen:?}"
        );
    }
    let mut window = show(0, Screen::Population);
    window.shell.select(without);
    let note = "It is counted at the first market, a week after the start.";
    assert!(window.settled().shows(note));
}

#[test]
fn serfs_and_enslaved_people_are_named_as_what_they_are_until_they_are_free() {
    let mut defs = Defs::clone(&CHANNEL_1836);
    let laws = &defs.governance.laws;
    let law = |key: &str| laws.ids().find(|id| laws[*id].key == key).expect(key);
    let (serfdom, slavery, free_labor) = (law("serfdom"), law("slavery"), law("free_labor"));
    let country = defs.scenario.player.expect("Britain is played");
    defs.scenario.countries[country].laws = vec![serfdom, slavery];
    let mut start = defs.scenario.pops.iter();
    let laborers = start.find(|pop| defs.professions[pop.profession].key == "laborers");
    let mut enslaved = laborers.expect("London has some").clone();
    (enslaved.size, enslaved.enslaved) = (3000, true);
    // First, because the table scrolls.
    defs.scenario.pops.insert(0, enslaved);
    let defs = Arc::new(defs);
    let mut world = World::new(Arc::clone(&defs), 42);
    let flat = ShellState {
        groups: Groups::flat(),
        ..docked(Screen::Population)
    };
    let show = |world: &World| Window {
        defs: Arc::clone(&defs),
        ..Window::new(watched(world.clone(), 7), flat.clone())
    };
    let mut window = show(&world);
    let drawn = window.settled();
    for label in ["Serfs", "Enslaved", "Enslaved laborers"] {
        assert!(drawn.shows(label), "{label}");
    }
    let figures = Arc::clone(&window.snapshot.figures);
    let mut unpaid = figures.iter();
    let unpaid = unpaid.find(|(measure, _)| matches!(measure, Measure::UnpaidWork(_)));
    let (_, figure) = unpaid.expect("the enslaved laborers have the figure");
    let sum: f64 = figure.terms.iter().map(|term| term.amount).sum();
    assert!(figure.value > 0.0 && (sum - figure.value).abs() < 1e-9);

    let law = free_labor;
    let abolish = WorldCommand::EnactLaw { country, law };
    world.submit(abolish).expect("Britain can end it");
    let drawn = show(&world).settled();
    assert!(drawn.shows("Serfs"));
    for label in ["Enslaved", "Enslaved laborers"] {
        assert!(!drawn.shows(label), "{label}");
    }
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
