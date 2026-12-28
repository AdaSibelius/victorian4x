//! How treaties are made and broken, and what countries think of each other because of them.

use defs::Cause;
use sim::CommandRejection;

use super::*;

fn propose(pact: Pact) -> WorldCommand {
    WorldCommand::ProposePact {
        country: BRITAIN,
        partner: FRANCE,
        pact,
    }
}

fn answer(country: CountryId, accept: bool) -> WorldCommand {
    WorldCommand::AnswerPact {
        country,
        treaty: TreatyId(0),
        accept,
    }
}

#[test]
fn a_pact_takes_an_offer_and_a_signature() {
    let mut world = theater(|_| {});
    order(&mut world, propose(Pact::Trade));
    let pact = |world: &World| world.state().diplomacy.pact(FRANCE, BRITAIN, Pact::Trade);
    assert_eq!(pact(&world), None);
    let refused = [
        (propose(Pact::Trade), CommandRejection::AlreadyProposed),
        // Nobody signs for someone else.
        (answer(BRITAIN, true), CommandRejection::UnknownTreaty),
        (answer(PRUSSIA, true), CommandRejection::UnknownTreaty),
    ];
    for (command, reason) in refused {
        assert_eq!(world.submit(command), Err(reason), "{command:?}");
    }
    let mut declined = world.clone();
    order(&mut declined, answer(FRANCE, false));
    assert_eq!(pact(&declined), None);
    order(&mut declined, propose(Pact::Trade));

    order(&mut world, answer(FRANCE, true));
    assert_eq!(pact(&world), Some(TreatyId(0)));
    let twice = Err(CommandRejection::AlreadyAgreed);
    assert_eq!(world.submit(propose(Pact::Trade)), twice);
    let itself = WorldCommand::ProposePact {
        country: BRITAIN,
        partner: BRITAIN,
        pact: Pact::Trade,
    };
    assert_eq!(world.submit(itself), Err(CommandRejection::WithItself));
}

#[test]
fn an_offer_without_an_answer_lapses_on_its_last_day() {
    let mut world = theater(|defs| defs.diplomacy.pacts.proposal_days = 10);
    order(&mut world, propose(Pact::Transit));
    run(&mut world, 9);
    assert_eq!(world.clone().submit(answer(FRANCE, true)), Ok(()));
    run(&mut world, 1);
    let late = Err(CommandRejection::UnknownTreaty);
    assert_eq!(world.submit(answer(FRANCE, true)), late);
}

#[test]
fn a_trade_pact_halves_tariffs_both_ways_until_someone_breaks_it() {
    let mut world = theater(|defs| defs.economy.freight.starting_tariff = 0.3);
    let rates = |world: &World| {
        [[BRITAIN, FRANCE], [FRANCE, BRITAIN], [BRITAIN, PRUSSIA]]
            .map(|[importer, partner]| world.explain_tariff_rate(importer, partner, COAL, None))
    };
    assert_eq!(rates(&world), [0.3; 3]);
    let treaty = sign(&mut world, BRITAIN, FRANCE, Pact::Trade);
    // diplomacy.ron: a trade pact takes off 50%.
    assert_eq!(rates(&world), [0.15, 0.15, 0.3]);
    let mut terms = Vec::new();
    world.explain_tariff_rate(BRITAIN, FRANCE, COAL, Some(&mut terms));
    assert_eq!(terms[1].cause, Cause::Treaty(treaty));

    let before = world.explain_relations(BRITAIN, FRANCE, None);
    let end = |country| WorldCommand::EndTreaty { country, treaty };
    let stranger = Err(CommandRejection::UnknownTreaty);
    assert_eq!(world.submit(end(PRUSSIA)), stranger);
    order(&mut world, end(FRANCE));
    assert_eq!(rates(&world), [0.3; 3]);
    // Gone are the 10 points of the pact, 15 more for breaking it, and 40 * 0.15 for tariffs.
    let after = world.explain_relations(BRITAIN, FRANCE, None);
    assert_close(after - before, -10.0 - 15.0 - 6.0);
}

#[test]
fn relations_are_the_same_both_ways_and_past_deeds_fade() {
    let mut world = theater(|_| {});
    let treaty = sign(&mut world, BRITAIN, FRANCE, Pact::Transit);
    let country = FRANCE;
    order(&mut world, WorldCommand::EndTreaty { country, treaty });
    let deeds = |world: &World| {
        let mut terms = Vec::new();
        world.explain_relations(BRITAIN, FRANCE, Some(&mut terms));
        let deeds = terms.iter().find(|term| term.cause == Cause::PastDeeds);
        deeds.expect("a pact was broken").amount
    };
    assert_eq!(deeds(&world), -15.0);
    assert_eq!(
        world.explain_relations(BRITAIN, FRANCE, None),
        world.explain_relations(FRANCE, BRITAIN, None)
    );
    // Two monthly counts, on 1 February and 1 March, take off 2% each.
    run(&mut world, 65);
    assert_close(deeds(&world), -15.0 * 0.98 * 0.98);
}

#[test]
fn a_country_wants_a_trade_pact_more_the_more_it_is_charged() {
    let mut world = theater(|defs| defs.economy.freight.starting_tariff = 0.1);
    let wish = |world: &World| world.explain_treaty_acceptance(BRITAIN, FRANCE, Pact::Trade, None);
    let before = wish(&world);
    for good in world.defs().goods.ids() {
        let raise = WorldCommand::SetTariff {
            country: BRITAIN,
            partner: FRANCE,
            good,
            permille: 400,
        };
        submit(&mut world, raise);
    }
    run(&mut world, 1);
    // 50 points for each 100% charged more, less half of the relations that 15% more on average
    // cost at 40 points for each 100%.
    assert_close(wish(&world) - before, 50.0 * 0.3 - 0.5 * 40.0 * 0.15);
}

#[test]
fn a_strong_country_is_a_better_ally() {
    let mut world = theater(|_| {});
    let wish =
        |world: &World| world.explain_treaty_acceptance(BRITAIN, FRANCE, Pact::Alliance, None);
    let before = wish(&world);
    raise(&mut world, BRITAIN, ARMY, 5);
    // All the forces of both are British.
    assert_close(wish(&world) - before, 20.0);
    raise(&mut world, FRANCE, ARMY, 5);
    run(&mut world, 60);
    let gain = wish(&world) - before;
    assert!((gain - 10.0).abs() < 0.1, "{gain}");
}

#[test]
fn relations_and_the_wish_for_pacts_are_explained_by_their_terms() {
    let mut world = theater(|_| {});
    raise(&mut world, BRITAIN, ARMY, 2);
    sign(&mut world, BRITAIN, PRUSSIA, Pact::Defense);
    war_for(&mut world, &[Demand::Reparations]);
    for [a, b] in [[BRITAIN, FRANCE], [BRITAIN, PRUSSIA], [PRUSSIA, FRANCE]] {
        let relations = world.explain_relations(a, b, None);
        assert_explained(relations, |out| world.explain_relations(a, b, out));
        for pact in Pact::ALL {
            let wish = world.explain_treaty_acceptance(a, b, pact, None);
            assert_explained(wish, |out| world.explain_treaty_acceptance(a, b, pact, out));
        }
    }
    // Enemies cannot agree on anything but peace.
    let refused = Err(CommandRejection::Opponents);
    assert_eq!(world.submit(propose(Pact::Trade)), refused);
}
