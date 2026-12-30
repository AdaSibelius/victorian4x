//! The Concert page: taking sides, trading demands, and paying for what a leader signed.

use defs::{Bargain, CountryId, Demand, Demands, Measure, Pact, WarId, WorldCommand};
use sim::World;

use super::{console, ordered, watched, Window, BRITAIN, FRANCE, QUIET_1836, WAR};
use crate::alerts::alerts;
use crate::selection::Subject;
use crate::talks::DiplomacyPage;

const PRUSSIA: CountryId = CountryId(2);

fn give(world: &mut World, command: WorldCommand) {
    assert_eq!(world.submit(command), Ok(()), "{command:?}");
    world.tick_day();
}

fn play(country: CountryId, target: CountryId, list: &[Demand]) -> WorldCommand {
    WorldCommand::StartPlay {
        country,
        target,
        demands: Demands::new(list).expect("they are few"),
    }
}

/// The page with a conflict picked, and room for all of it.
fn concert(world: World) -> Window {
    let mut window = console(watched(world, 0));
    window.shell.diplomacy_page = DiplomacyPage::Concert;
    window.shell.select(Subject::War(WAR));
    window
}

fn kinds(window: &Window) -> Vec<&'static str> {
    let found = alerts(window.facts());
    found.into_iter().map(|alert| alert.kind).collect()
}

/// France makes demands of Prussia, which has a defense pact with Britain.
fn called() -> World {
    let mut world = World::new(QUIET_1836.clone(), 42);
    let (country, partner) = (BRITAIN, PRUSSIA);
    let pact = Pact::Defense;
    give(
        &mut world,
        WorldCommand::ProposePact {
            country,
            partner,
            pact,
        },
    );
    let treaty = world.state().diplomacy.treaties.ids().last();
    let answer = WorldCommand::AnswerPact {
        country: PRUSSIA,
        treaty: treaty.expect("it was just proposed"),
        accept: true,
    };
    give(&mut world, answer);
    give(&mut world, play(FRANCE, PRUSSIA, &[Demand::Reparations]));
    world
}

#[test]
fn a_player_who_is_called_can_join_with_a_demand_or_refuse() {
    let mut window = concert(called());
    assert!(kinds(&window).contains(&"Called to arms"));
    let drawn = window.settled();
    for text in [
        "We are called for help",
        "Called for help: Britain",
        "Spheres",
        "Partitions",
    ] {
        assert!(drawn.shows(text), "{text}");
    }
    let (country, war) = (BRITAIN, WAR);
    window.shell.talks.claim = Some(Demand::Reparations);
    let join = |with, demand| WorldCommand::JoinSide {
        country,
        war,
        with,
        demand,
    };
    let answer = window.click("Join Prussia");
    assert_eq!(answer, ordered(join(PRUSSIA, Some(Demand::Reparations))));
    let refuse = WorldCommand::RefuseCall { country, war };
    assert_eq!(window.click("Refuse to help"), ordered(refuse));
}

/// Britain and France demand something of each other, and their leaders meet.
fn conference() -> (World, [Demand; 3]) {
    let mut world = World::new(QUIET_1836.clone(), 42);
    let ports = |world: &World, country, target| {
        let mut all = world.demandable(country, target).into_iter();
        let port = all.find(|demand| matches!(demand, Demand::TreatyPort(_)));
        port.expect("both have a port")
    };
    let ours = [ports(&world, BRITAIN, FRANCE), Demand::Reparations];
    let theirs = ports(&world, FRANCE, BRITAIN);
    give(&mut world, play(BRITAIN, FRANCE, &ours));
    let (country, war) = (FRANCE, WAR);
    let demand = theirs;
    give(
        &mut world,
        WorldCommand::AddDemand {
            country,
            war,
            demand,
        },
    );
    give(&mut world, WorldCommand::CallConference { country, war });
    (world, [ours[0], ours[1], theirs])
}

#[test]
fn a_deal_is_ticked_together_and_both_sides_are_shown_what_it_is_worth() {
    let (world, [port, _, theirs]) = conference();
    let mut window = concert(world.clone());
    let (ours, their) = (
        format!("We get: {}", window.facts().demand(port)),
        format!("They get: {}", window.facts().demand(theirs)),
    );
    window.click(&ours);
    window.click(&their);
    let one = |demand| Demands::new(&[demand]).expect("it is one");
    let gains = [one(port), one(theirs)];
    let drawn = window.settled();
    let header = drawn.position("They would sign");
    let shown = drawn.texts.iter().find(|text| {
        (text.center.y - header.y).abs() < 6.0 && text.text.contains(|c: char| c.is_ascii_digit())
    });
    let worth = world.explain_deal(WAR, 1, &gains, None);
    let shown = shown.expect("a number").text.replace('−', "-");
    let shown: f64 = shown.parse().expect("points");
    assert!((shown - worth).abs() < 0.06, "{shown} for {worth}");
    let offer = WorldCommand::OfferDeal {
        country: BRITAIN,
        war: WAR,
        bargain: Bargain {
            asks: gains[0],
            grants: gains[1],
        },
    };
    assert_eq!(window.click("Offer this deal"), ordered(offer));
}

#[test]
fn a_member_is_asked_before_its_leader_gives_away_what_it_has() {
    let mut world = called();
    let war: WarId = WAR;
    let all = |world: &World| world.demandable(FRANCE, BRITAIN);
    let join = WorldCommand::JoinSide {
        country: BRITAIN,
        war,
        with: PRUSSIA,
        demand: None,
    };
    give(&mut world, join);
    let port = all(&world).into_iter();
    let mut port = port.filter(|demand| matches!(demand, Demand::TreatyPort(_)));
    let demand = port.next().expect("Britain has ports");
    let country = FRANCE;
    for command in [
        WorldCommand::AddDemand {
            country,
            war,
            demand,
        },
        WorldCommand::CallConference { country, war },
        WorldCommand::OfferDeal {
            country,
            war,
            bargain: Bargain {
                asks: Demands::new(&[demand]).expect("it is one"),
                grants: Demands::default(),
            },
        },
        WorldCommand::AcceptDeal {
            country: PRUSSIA,
            war,
        },
    ] {
        give(&mut world, command);
    }
    let mut window = concert(world);
    assert!(kinds(&window).contains(&"Deal at our cost"));
    let days = Measure::Crisis(defs::CrisisMeasure::AnswerDays { war });
    assert!(window.facts().value(days).is_some_and(|days| days > 0.0));
    let country = BRITAIN;
    for (label, agree) in [("Agree", true), ("Refuse", false)] {
        let command = WorldCommand::AnswerDeal {
            country,
            war,
            agree,
        };
        assert_eq!(window.click(label), ordered(command));
    }
}
