//! What a player reads in the top bar in the first five weeks on Earth, day by day.
//!
//! `cargo test -p app first_five_weeks -- --ignored --nocapture`

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use defs::{Bargain, CountryId, Demand, Demands, NodeId, TickSpeed, WarId, WorldCommand};
use runner::Projector;
use sim::World;

use super::earth_map::EARTH_1836;
use super::Window;
use crate::shell::{Screen, ShellState};

const DAYS: u64 = 5 * 7;
/// These may move on any day. Freight and forces do, and so do the problems that they cause.
const DAILY: [&str; 4] = ["Freight", "Readiness", "Alerts", "Diplomatic"];
/// What interest groups think is counted on the first of a month, whatever happens before.
const MONTHLY: [&str; 1] = ["Unrest"];

const BRITAIN: &str = "britain";

fn country(key: &str) -> CountryId {
    let countries = &EARTH_1836.scenario.countries;
    let found = countries.ids().find(|id| countries[*id].key == key);
    found.expect("it is on the map")
}

fn ancona() -> NodeId {
    let nodes = &EARTH_1836.scenario.nodes;
    let found = nodes.ids().find(|id| nodes[*id].key == "ancona");
    found.expect("it is on the map")
}

/// How the operator took Ancona from the Papal States by 8 January and found the problems of `#19`:
/// demand it, call a conference, and offer them peace for it. One order a day.
fn opening() -> [WorldCommand; 3] {
    let (britain, war) = (country(BRITAIN), WarId(0));
    let demands = Demands::new(&[Demand::Cession(ancona())]).expect("it is one");
    [
        WorldCommand::StartPlay {
            country: britain,
            target: country("papal_states"),
            demands,
        },
        WorldCommand::CallConference {
            country: britain,
            war,
        },
        WorldCommand::OfferDeal {
            country: britain,
            war,
            bargain: Bargain {
                asks: demands,
                grants: Demands::default(),
            },
        },
    ]
}

/// The figures of the top bar by their names, as they are written there.
fn top_bar(window: &mut Window) -> Vec<(String, String)> {
    let drawn = window.settled();
    let below = drawn.position(&format!("F1 {}", Screen::Cabinet.label())).y;
    let texts = drawn
        .texts
        .into_iter()
        .map(|text| (text.center.y, text.text));
    // The controls of time come first, and then every name before its figures.
    let shown = texts.skip_while(|(_, text)| text != "+1 day").skip(1);
    let mut figures: Vec<(String, String)> = Vec::new();
    for (_, text) in shown.take_while(|(y, _)| *y < below - 5.0) {
        if let Some((name, count)) = text.split_once(": ") {
            figures.push((name.to_owned(), count.to_owned()));
        } else if text.starts_with(char::is_alphabetic) {
            figures.push((text, String::new()));
        } else {
            let (_, figure) = figures.last_mut().expect("a figure has a name");
            *figure = format!("{figure} {text}").trim_start().to_owned();
        }
    }
    figures
}

fn names(powers: &[CountryId]) -> BTreeSet<&str> {
    let countries = &EARTH_1836.scenario.countries;
    powers
        .iter()
        .map(|id| countries[*id].name.as_str())
        .collect()
}

#[test]
#[ignore = "52 s: the stage `app-ignored` of the full gate runs it"]
fn first_five_weeks_on_earth_move_the_top_bar_only_when_something_is_counted() {
    let mut world = World::new(Arc::clone(&EARTH_1836), 42);
    let mut orders = opening().into_iter();
    let mut projector = Projector::default();
    let mut window = Window {
        defs: Arc::clone(&EARTH_1836),
        ..Window::new(
            projector.snapshot(&world, TickSpeed::Pause, None),
            ShellState::default(),
        )
    };
    let mut before = top_bar(&mut window);
    let first_powers = world.great_powers();
    let mut out_of_turn = BTreeMap::new();
    println!("1 Jan 1836: {before:?}, {:?}", names(&first_powers));
    for day in 1..=DAYS {
        if let Some(order) = orders.next() {
            assert_eq!(world.submit(order), Ok(()), "{order:?}");
        }
        world.tick_day();
        projector.day_passed(&world);
        window.snapshot = projector.snapshot(&world, TickSpeed::Pause, None);
        let date = world.state().date;
        let today = top_bar(&mut window);
        let powers = world.great_powers();
        println!("{date}: {today:?}, {:?}", names(&powers));

        assert_eq!(today.len(), before.len(), "{date}: a figure came or went");
        let (monthly, weekly) = (date.is_first_of_month(), day % 7 == 0);
        for ((name, now), (_, then)) in today.iter().zip(&before) {
            let name = name.as_str();
            let counted = monthly || (weekly && !MONTHLY.contains(&name));
            if now != then && !counted && !DAILY.contains(&name) {
                out_of_turn.insert((day, name.to_owned()), format!("{then} to {now}"));
            }
        }
        // The first wages show what everyone had before, not a different world.
        if day == 7 {
            assert_eq!(names(&powers), names(&first_powers), "{date}");
            let owner = world.state().nodes.owner[ancona()];
            assert_eq!(owner, Some(country(BRITAIN)), "the test needs a change");
        }
        before = today;
    }
    assert!(before.len() > 8, "the test reads the top bar: {before:?}");
    assert!(out_of_turn.is_empty(), "{out_of_turn:#?}");
}
