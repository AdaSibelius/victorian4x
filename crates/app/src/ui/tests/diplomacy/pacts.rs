//! Pacts on the Powers page: offered, answered, ended, and in the way of demands.

use defs::{Interrupt, Measure, Pact, WorldCommand};
use sim::World;

use super::{
    console, ordered, run_until, watched, Window, BRITAIN, CAMPAIGN, CHANNEL_1836, FRANCE,
    QUIET_1836,
};
use crate::alerts::alerts;

#[test]
fn pacts_are_proposed_ended_and_answered_from_the_console() {
    // The first of the six pacts that could be offered: France needs no protection.
    let quiet = World::new(QUIET_1836.clone(), 42);
    let mut window = console(watched(quiet, 0));
    let country = BRITAIN;
    let drawn = window.settled();
    let mut buttons: Vec<_> = drawn.texts.iter().filter(|t| t.text == "Propose").collect();
    assert_eq!(buttons.len(), 6);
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
