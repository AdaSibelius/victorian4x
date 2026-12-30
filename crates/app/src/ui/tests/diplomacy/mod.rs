//! The F10 console in peace, and the worlds that the tests of a war start from.

mod conflicts;
mod news;
mod other_screens;

use std::sync::{Arc, LazyLock};

use defs::{
    Command, CountryId, Defs, Demand, Demands, Interrupt, Measure, NodeId, Pact, Snapshot, WarId,
    WorldCommand,
};
use sim::World;

use super::{watched, Drawn, Window, CAMPAIGN, CHANNEL_1836, QUIET_1836};
use crate::alerts::alerts;
use crate::selection::Subject;
use crate::shell::{Screen, ShellState};

const BRITAIN: CountryId = CountryId(0);
const FRANCE: CountryId = CountryId(1);
const WAR: WarId = WarId(0);

/// Rivals who do not mind the risk of a war.
static RECKLESS: LazyLock<Arc<Defs>> = LazyLock::new(|| {
    let mut defs = Defs::clone(&CHANNEL_1836);
    defs.ai.statecraft.risk_of_war = 10.0;
    Arc::new(defs)
});

fn run_until(world: &mut World, reached: impl Fn(&World) -> bool) {
    for _ in 0..3 * 365 {
        if reached(world) {
            return;
        }
        world.tick_day();
    }
    panic!("not in three years: {:?}", world.state().log);
}

/// The day France makes demands of Britain, two months into the campaign and before any other
/// country makes some.
static THREATENED: LazyLock<World> = LazyLock::new(|| {
    let mut world = World::new(RECKLESS.clone(), 42);
    for _ in 0..60 {
        world.tick_day();
    }
    let (country, target) = (FRANCE, BRITAIN);
    let demandable = world.demandable(country, target);
    let play = WorldCommand::StartPlay {
        country,
        target,
        demands: Demands::new(&demandable[..1]).expect("it is one"),
    };
    assert_eq!(world.submit(play), Ok(()));
    world.tick_day();
    world
});

/// The war that follows, on the day a British node falls.
static INVADED: LazyLock<World> = LazyLock::new(|| {
    let mut world = THREATENED.clone();
    run_until(&mut world, |world| {
        !world.state().diplomacy.occupied.is_empty()
    });
    world
});

fn console(snapshot: Snapshot) -> Window {
    let shell = ShellState {
        docked: Some(Screen::Diplomacy),
        event_log_open: false,
        ..ShellState::default()
    };
    Window::new(snapshot, shell)
}

fn enemy(world: &World) -> CountryId {
    world.state().diplomacy.wars[WAR].sides[0].members[0]
}

/// The console with the country that attacks Britain picked.
fn console_against(world: &World) -> Window {
    let mut window = console(watched(world.clone(), 0));
    window.shell.select(Subject::Country(enemy(world)));
    window
}

/// Its name is on the map as well, to the left of the console or above the table.
fn pick_prussia(window: &mut Window) {
    let drawn = window.settled();
    let header = drawn.position("Relations");
    let mut names = drawn.texts.iter().filter(|text| text.text == "Prussia");
    let row = names.find(|name| (name.center.y - header.y).abs() < 80.0 && name.center.x > 1000.0);
    let row = row.expect("the table lists it").center;
    window.click_at(row);
}

fn ordered(command: WorldCommand) -> Vec<Command> {
    vec![Command::World(command)]
}

/// Texts that are a number and nothing else, such as "+12.5%".
fn numbers(drawn: &Drawn) -> impl Iterator<Item = &super::Text> {
    let is_part = |c: char| c.is_ascii_digit() || "£%.,+−".contains(c);
    drawn.texts.iter().filter(move |shown| {
        let text = shown.text.as_str();
        text.contains(|c: char| c.is_ascii_digit()) && text.chars().all(is_part)
    })
}

#[test]
fn rivals_are_listed_with_what_they_have_signed_and_how_they_stand_to_us() {
    let mut window = console(CAMPAIGN.clone());
    let drawn = window.settled();
    for text in [
        "Relations",
        "Threat",
        "France: Treaties",
        "Demands",
        "Wars & Fronts",
        "Nobody is at war.",
        "Frontier Colonies",
    ] {
        assert!(drawn.shows(text), "{text}");
    }
    // Picking another power brings up everything about it.
    pick_prussia(&mut window);
    assert!(window.settled().shows("Prussia: Treaties"));
}

#[test]
fn every_number_of_the_console_opens_terms_that_add_up_to_it() {
    // The Inspector stays closed, so that all numbers on screen are the console's own and those
    // of the top bar.
    for world in [&*THREATENED, &*INVADED] {
        let mut window = console_against(world);
        // The power stays picked, and its row is not highlighted.
        let pick_enemy = |window: &mut Window| {
            window.shell.select(Subject::Country(enemy(world)));
            window.shell.inspector_open = false;
            window.settled();
            window.shell.selection = None;
            window.settled();
        };
        pick_enemy(&mut window);
        let link = window.ctx.style().visuals.hyperlink_color;
        let drawn = window.settled();
        let shown: Vec<_> = numbers(&drawn).cloned().collect();
        assert!(shown.len() > 20, "{}", shown.len());
        for number in shown {
            // Speeds 1 to 5 are buttons.
            if number.color != link && number.text.len() == 1 {
                continue;
            }
            assert_eq!(number.color, link, "{number:?} is no link");
            // The number before may have been one of another power, which picked that one.
            pick_enemy(&mut window);
            window.click_at(number.center);
            window.shell.inspector_open = false;
            let chosen = window.shell.selection.expect("it opens a derivation");
            let facts = window.facts();
            let figure = match (chosen.measure, chosen.subject) {
                (Some(measure), _) => facts.figure(measure).expect("listed").clone(),
                (None, Subject::DraftDemands(draft)) => facts.answer_to(draft).expect("possible"),
                (None, other) => panic!("{number:?} opens {other:?}, which is no number"),
            };
            let sum: f64 = figure.terms.iter().map(|term| term.amount).sum();
            assert!((sum - figure.value).abs() < 0.01, "{chosen:?}: {figure:?}");
        }
    }
}

#[test]
fn pacts_are_proposed_ended_and_answered_from_the_console() {
    // The first of the five pacts that could be offered: France needs no protection.
    let quiet = World::new(QUIET_1836.clone(), 42);
    let mut window = console(watched(quiet, 0));
    let country = BRITAIN;
    let drawn = window.settled();
    let mut buttons: Vec<_> = drawn.texts.iter().filter(|t| t.text == "Propose").collect();
    assert_eq!(buttons.len(), 5);
    buttons.sort_by(|a, b| a.center.y.total_cmp(&b.center.y));
    let first = buttons[0].center;
    let propose = WorldCommand::ProposePact {
        country,
        partner: FRANCE,
        pact: Pact::Trade,
    };
    assert_eq!(window.click_at(first), ordered(propose));
    // Until the next day there is nothing more to order.
    window.snapshot.waiting = vec![propose];
    assert!(window.settled().shows("Ordered"));

    // France offers a trade pact on the first of May, and it waits.
    let mut world = World::new(CHANNEL_1836.clone(), 42);
    let offer = Interrupt::PactProposed;
    let offered = |world: &World| {
        let log = world.state().log.iter();
        let treaties = &world.state().diplomacy.treaties;
        let mut offers = log.filter_map(|entry| match entry.interrupt {
            Interrupt::PactProposed(id) if treaties[id].countries == [FRANCE, BRITAIN] => Some(id),
            _ => None,
        });
        offers.next()
    };
    run_until(&mut world, |world| offered(world).is_some());
    let treaty = offered(&world).expect("it was just made");
    let mut window = console(watched(world.clone(), 0));
    assert!(window.settled().shows("Offered by France"));
    let event = window.facts().event(offer(treaty));
    assert_eq!(event, "France offers Britain a trade pact.");
    let is_reported = |window: &Window| {
        let found = alerts(window.facts());
        let mut found = found.iter().filter(|alert| alert.kind == "Treaty offer");
        found.any(|alert| alert.measure == Measure::TreatyDays(treaty))
    };
    assert!(is_reported(&window));
    let answer = |accept| WorldCommand::AnswerPact {
        country,
        treaty,
        accept,
    };
    assert_eq!(window.click("Refuse"), ordered(answer(false)));
    assert_eq!(window.click("Sign"), ordered(answer(true)));

    world.submit(answer(true)).expect("it waits for Britain");
    let mut window = console(watched(world, 1));
    assert!(!is_reported(&window));
    let end = WorldCommand::EndTreaty { country, treaty };
    assert_eq!(window.click("End"), ordered(end));
}

#[test]
fn a_play_is_put_together_from_demands_and_shows_what_the_answer_would_be() {
    let mut window = console(CAMPAIGN.clone());
    assert!(!window.settled().shows("Make demands"));
    window.click("Reparations");
    let demands = Demands::new(&[Demand::Reparations]).expect("four fit");
    assert_eq!(window.shell.negotiation.demands(), demands);
    let play = WorldCommand::StartPlay {
        country: BRITAIN,
        target: FRANCE,
        demands,
    };
    assert_eq!(window.click("Make demands"), ordered(play));
    // Demands on one power are not carried over to another.
    pick_prussia(&mut window);
    assert!(!window.settled().shows("Make demands"));
}

#[test]
fn colonies_are_launched_and_abandoned_from_the_console() {
    let frontier = |window: &Window, node| window.facts().node(node).to_owned();
    let mut window = console(CAMPAIGN.clone());
    let drawn = window.settled();
    let owners = &window.snapshot.owners;
    let free: Vec<NodeId> = owners.ids().filter(|n| owners[*n].is_none()).collect();
    assert_eq!(free.len(), 2);
    let mut launch: Vec<_> = drawn.texts.iter().filter(|t| t.text == "Launch").collect();
    launch.sort_by(|a, b| a.center.y.total_cmp(&b.center.y));
    assert_eq!(launch.len(), free.len());
    let (country, node) = (BRITAIN, free[0]);
    let first = launch[0].center;
    let claim = WorldCommand::ClaimFrontier { country, node };
    assert_eq!(window.click_at(first), ordered(claim));

    let mut world = World::new(CHANNEL_1836.clone(), 42);
    world.submit(claim).expect("Britain can reach it by sea");
    let mut window = console(watched(world, 40));
    assert_eq!(window.snapshot.colonies.get(&node), Some(&BRITAIN));
    assert!(window.settled().shows(&frontier(&window, node)));
    let progress = Measure::ColonyProgress(node);
    assert!(window.facts().figure(progress).is_some());
    let abandon = WorldCommand::AbandonColony { country, node };
    assert_eq!(window.click("Abandon"), ordered(abandon));
}
#[test]
fn a_treaty_that_keeps_the_peace_takes_the_place_of_the_button() {
    let mut window = console(CAMPAIGN.clone());
    window.click("Reparations");
    let alliance = defs::TreatyRow {
        terms: defs::TreatyTerms::Pact(Pact::Alliance),
        countries: [BRITAIN, FRANCE],
        phase: defs::TreatyPhase::InForce { until: None },
    };
    window.snapshot.treaties = window
        .snapshot
        .treaties
        .iter()
        .copied()
        .chain([alliance])
        .collect();
    let drawn = window.settled();
    assert!(drawn.shows("Alliance pact in force") && !drawn.shows("Make demands"));
}
