//! What a player under attack sees and can do: on F10, on the Military lens, and as alerts.

use defs::{Demand, Demands, Interrupt, Measure, WarPhase, WorldCommand};

use sim::World;

use super::super::{watched, QUIET_1836};
use super::{
    console, console_against, enemy, ordered, run_until, BRITAIN, FRANCE, INVADED, THREATENED, WAR,
};
use crate::alerts::alerts;
use crate::facts::drafts::{Draft, DraftDemands};
use crate::selection::Subject;
use crate::shell::MapLens;
use crate::ui::map::{legend, lenses, military};

#[test]
fn a_threatened_player_can_give_in_or_declare_war() {
    let mut window = console_against(&THREATENED);
    let drawn = window.settled();
    assert!(drawn.shows("Demands of us") && drawn.shows("Makes demands of us"));
    let found = alerts(window.facts());
    let ultimatum = found.iter().find(|alert| alert.kind == "Ultimatum");
    let ultimatum = ultimatum.expect("war is 60 days away");
    assert_eq!(ultimatum.measure, Measure::PlayDays(WAR));
    let country = BRITAIN;
    let commands = [
        ("Give in", WorldCommand::Concede { country, war: WAR }),
        (
            "Declare war",
            WorldCommand::DeclareWar { country, war: WAR },
        ),
    ];
    for (label, command) in commands {
        assert_eq!(window.click(label), ordered(command), "{label}");
    }
}

#[test]
fn peace_is_offered_and_signed_from_the_console() {
    let mut window = console_against(&INVADED);
    let drawn = window.settled();
    assert!(drawn.shows("Peace terms") && drawn.shows("At war with us"));
    assert!(!drawn.shows("Propose"), "no pacts with an enemy");
    let (country, war) = (BRITAIN, WAR);
    let demands = Demands::default();
    let offer = WorldCommand::OfferPeace {
        country,
        war,
        demands,
    };
    assert_eq!(window.click("Offer peace"), ordered(offer));

    let mut world = INVADED.clone();
    run_until(&mut world, |world| {
        let war = &world.state().diplomacy.wars[WAR];
        war.sides[0].offer.is_some() || war.phase == WarPhase::Over
    });
    assert_ne!(world.state().diplomacy.wars[WAR].phase, WarPhase::Over);
    let mut window = console_against(&world);
    let found = alerts(window.facts());
    assert!(found.iter().any(|alert| alert.kind == "Peace offer"));
    let sign = WorldCommand::AcceptPeace { country, war };
    assert_eq!(window.click("Sign peace"), ordered(sign));
}

#[test]
fn the_military_lens_and_the_alerts_follow_a_war() {
    let window = {
        let mut window = console(watched(INVADED.clone(), 0));
        window.shell.docked = None;
        window.shell.lens = MapLens::Military;
        window
    };
    let facts = window.facts();
    let snapshot = &window.snapshot;
    let report = legend::lens_report(facts, MapLens::Military, None);
    assert!(!report.status.expect("a war goes on").starts_with("No "));

    let (node, by) = snapshot.occupied.iter().next().expect("one fell");
    let held = lenses::node_visual(facts, MapLens::Military, None, *node);
    let badge = held.badge.expect("it is occupied");
    let holder = format!("Held by {}", facts.country(*by));
    assert!(badge.contains(&holder), "{badge}");

    let mut fronts = snapshot.fronts.ids();
    let front = fronts.find(|id| snapshot.fronts[*id].open);
    let front = front.expect("the war is not over");
    let visual = lenses::link_visual(facts, MapLens::Military, snapshot.fronts[front].link);
    assert_eq!(visual.color, military::FRONT);
    let position = Measure::FrontPosition(front);
    assert_eq!(visual.click_target, position.into());

    let kinds: Vec<_> = alerts(facts).iter().map(|alert| alert.kind).collect();
    assert!(kinds.contains(&"Land lost"), "{kinds:?}");
    let event = facts.event(Interrupt::NodeTaken {
        node: *node,
        by: *by,
    });
    assert_eq!(
        event,
        format!("{} takes {}.", facts.country(*by), facts.node(*node))
    );
}

#[test]
fn the_answer_to_a_draft_is_what_the_other_country_would_say() {
    let demands = Demands::new(&[Demand::Reparations]).expect("four fit");
    let world = &*INVADED;
    let window = console(watched(world.clone(), 0));
    let target = enemy(world);
    let draft = |war| {
        Draft::Demands(DraftDemands {
            target,
            war,
            demands,
        })
    };
    let answer = |war| {
        window
            .facts()
            .answer_to(draft(war))
            .expect("possible")
            .1
            .value
    };
    let signs = world.explain_peace_acceptance(WAR, 0, &demands, None);
    assert!((answer(Some(WAR)) - signs).abs() < 0.01);
    let gives_in = world.explain_submission(BRITAIN, target, &demands, None);
    assert!((answer(None) - gives_in).abs() < 0.01);
}

#[test]
fn giving_in_names_its_price_and_stands_apart_from_the_offer() {
    let mut world = INVADED.clone();
    let drawn = console_against(&world).settled();
    let wanted = world.state().diplomacy.wars[WAR].sides[0].demands();
    let price = {
        let window = console(watched(world.clone(), 0));
        window.facts().demands(&wanted)
    };
    let price = format!("They went to war for: {price}");
    let [offer, price, give_in] = ["Offer peace", &price, "Give in"].map(|text| {
        let position = drawn.position(text);
        position.y
    });
    assert!(offer < price && price < give_in);

    let answer = "They decide within a week.";
    assert!(!drawn.shows(answer));
    let offer = WorldCommand::OfferPeace {
        country: BRITAIN,
        war: WAR,
        demands: Demands::default(),
    };
    assert_eq!(world.submit(offer), Ok(()));
    world.tick_day();
    assert!(console_against(&world).settled().shows(answer));
}

/// Britain made demands of France, and it came to war. The rules let Britain give in only if France
/// demands something, too.
#[test]
fn whoever_started_a_war_can_give_in_to_the_demands_of_the_other_side() {
    let (country, target, war) = (BRITAIN, FRANCE, WAR);
    let started = |counter: bool| {
        let mut world = World::new(QUIET_1836.clone(), 42);
        let mut order = |command| {
            assert_eq!(world.submit(command), Ok(()), "{command:?}");
            world.tick_day();
        };
        order(WorldCommand::StartPlay {
            country,
            target,
            demands: Demands::new(&[Demand::Reparations]).expect("four fit"),
        });
        if counter {
            order(WorldCommand::AddDemand {
                country: target,
                war,
                demand: Demand::Reparations,
            });
        }
        order(WorldCommand::DeclareWar { country, war });
        let mut window = console(watched(world.clone(), 0));
        window.shell.select(Subject::Country(target));
        (world, window)
    };
    let concede = WorldCommand::Concede { country, war };

    let (mut world, mut window) = started(true);
    assert!(window.settled().shows("They demand: Reparations"));
    assert_eq!(window.click("Give in"), ordered(concede));
    assert_eq!(world.submit(concede), Ok(()));

    let (mut world, mut window) = started(false);
    let drawn = window.settled();
    assert!(drawn.shows("Offer peace") && !drawn.shows("Give in"));
    assert!(world.submit(concede).is_err());
}

#[test]
fn forces_abroad_are_shown_as_those_of_their_country() {
    let mut window = console(watched(INVADED.clone(), 0));
    let enemy = enemy(&INVADED);
    let forces = &window.snapshot.formations;
    let mut theirs = forces.ids().filter(|id| forces[*id].country == enemy);
    let force = theirs.next().expect("it invades us");
    let mut owners = window.snapshot.owners.ids();
    let london = owners.find(|node| window.facts().node(*node) == "London");
    let london = london.expect("it is on the map");
    for (id, row) in window.snapshot.formations.iter_mut().enumerate() {
        row.voyage = None;
        row.node = if id == force.0 as usize {
            london
        } else {
            row.node
        };
    }
    window.snapshot.occupied.clear();
    let visual = lenses::node_visual(window.facts(), MapLens::Military, None, london);
    let badge = visual.badge.expect("an army is there");
    let name = window.facts().country(enemy).to_owned();
    assert!(badge.contains(&format!("1 force of {name}")), "{badge}");
}
