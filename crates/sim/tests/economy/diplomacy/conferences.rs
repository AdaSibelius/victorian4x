//! Conferences: what leaders sign to avoid a war, and what their allies make of it.

use defs::Bargain;
use sim::CommandRejection;

use super::crises::{add, crisis, is_over, pays, CAPE_PORT, CEDE_WIGAN};
use super::*;

fn confer(country: CountryId) -> WorldCommand {
    WorldCommand::CallConference { country, war: WAR }
}

fn offer(country: CountryId, asks: &[Demand], grants: &[Demand]) -> WorldCommand {
    WorldCommand::OfferDeal {
        country,
        war: WAR,
        bargain: Bargain {
            asks: demands(asks),
            grants: demands(grants),
        },
    }
}

fn accept(country: CountryId) -> WorldCommand {
    WorldCommand::AcceptDeal { country, war: WAR }
}

fn answer(country: CountryId, agree: bool) -> WorldCommand {
    WorldCommand::AnswerDeal {
        country,
        war: WAR,
        agree,
    }
}

#[test]
fn leaders_trade_demands_of_both_sides_at_a_conference_that_puts_the_war_off() {
    let mut world = crisis(|defs| {
        defs.diplomacy.plays.days = 20;
        defs.diplomacy.crises.conference_days = 30;
    });
    order(&mut world, add(FRANCE, Demand::Reparations));
    let nowhere = world.submit(offer(BRITAIN, &[CEDE_WIGAN], &[]));
    assert_eq!(nowhere, Err(CommandRejection::NoConference));
    run(&mut world, 10);
    order(&mut world, confer(FRANCE));
    let second = world.submit(confer(BRITAIN));
    assert_eq!(second, Err(CommandRejection::HadConference));
    // Without the conference the war would have begun 20 days after the demands.
    run(&mut world, 15);
    assert!(!at_war(&world));
    let strange = world.submit(offer(BRITAIN, &[Demand::TreatyPort(PARIS)], &[]));
    assert_eq!(strange, Err(CommandRejection::NotDemanded));
    assert_eq!(world.submit(accept(FRANCE)), Err(CommandRejection::NoOffer));

    let mut failed = world.clone();
    run(&mut failed, 14);
    assert!(!at_war(&failed));
    run(&mut failed, 1);
    assert!(at_war(&failed), "30 days of talks are over");

    let both = offer(BRITAIN, &[CEDE_WIGAN], &[Demand::Reparations]);
    order(&mut world, both);
    order(&mut world, accept(FRANCE));
    assert!(is_over(&world));
    assert_eq!(world.state().nodes.owner[WIGAN], Some(BRITAIN));
    assert!(pays(&world, BRITAIN, FRANCE));
}

/// Prussia has joined France, and Britain's ally at home demands its port. The leaders agree on
/// that and nothing else.
fn cape_signed_away() -> World {
    let mut world = crisis(|_| {});
    order(&mut world, join(PRUSSIA, FRANCE, None));
    order(&mut world, add(BRITAIN, CAPE_PORT));
    order(&mut world, confer(BRITAIN));
    order(&mut world, offer(BRITAIN, &[CAPE_PORT], &[]));
    order(&mut world, accept(FRANCE));
    world
}

fn has_port(world: &World) -> bool {
    let mut treaties = world.state().diplomacy.in_force();
    treaties.any(|(_, t)| t.terms == TreatyTerms::TreatyPort(CAPE) && t.countries[0] == BRITAIN)
}

#[test]
fn a_member_gives_up_what_its_leader_signed_away_only_if_it_agrees() {
    let world = cape_signed_away();
    assert!(!is_over(&world) && !has_port(&world), "Prussia is asked");
    assert_eq!(
        world.clone().submit(answer(FRANCE, true)),
        Err(CommandRejection::NotAsked)
    );
    let mut agreed = world.clone();
    order(&mut agreed, answer(PRUSSIA, true));
    assert!(is_over(&agreed) && has_port(&agreed));

    // Without an answer in 14 days it has refused, too.
    let mut refused = world.clone();
    order(&mut refused, answer(PRUSSIA, false));
    let mut silent = world;
    run(&mut silent, 14);
    for world in [refused, silent] {
        assert!(is_over(&world) && !has_port(&world));
        let alone = &world.state().diplomacy.wars[WarId(1)];
        assert_eq!(alone.sides[0].members, [BRITAIN]);
        assert_eq!(alone.sides[1].members, [PRUSSIA]);
        assert_eq!(alone.sides[0].demands(), demands(&[CAPE_PORT]));
        let truce = |a, b| {
            let mut treaties = world.state().diplomacy.in_force();
            treaties.any(|(_, t)| t.terms == TreatyTerms::Truce && t.binds(a, b))
        };
        assert!(truce(BRITAIN, FRANCE) && !truce(BRITAIN, PRUSSIA));
    }
}

#[test]
fn whoever_demanded_something_receives_it_and_who_gets_nothing_blames_the_leader() {
    let mut world = crisis(|_| {});
    order(
        &mut world,
        join(PRUSSIA, BRITAIN, Some(Demand::Reparations)),
    );
    order(&mut world, confer(BRITAIN));
    let friendly = world.explain_relations(BRITAIN, PRUSSIA, None);

    let mut shared = world.clone();
    order(&mut shared, offer(BRITAIN, &[Demand::Reparations], &[]));
    order(&mut shared, accept(FRANCE));
    assert!(pays(&shared, FRANCE, PRUSSIA));
    assert_close(shared.explain_relations(BRITAIN, PRUSSIA, None), friendly);

    order(&mut world, offer(BRITAIN, &[CEDE_WIGAN], &[]));
    order(&mut world, accept(FRANCE));
    assert_eq!(world.state().nodes.owner[WIGAN], Some(BRITAIN));
    assert!(!pays(&world, FRANCE, PRUSSIA));
    let hurt = world.explain_relations(BRITAIN, PRUSSIA, None);
    assert_close(hurt, friendly - 10.0);
}

#[test]
fn a_deal_is_worth_what_it_brings_against_the_odds_of_a_war() {
    let mut world = crisis(|_| {});
    order(&mut world, add(FRANCE, Demand::Reparations));
    let wigan = world.explain_stake(WAR, 0, CEDE_WIGAN, None);
    assert_close(world.explain_stake(WAR, 1, Demand::Reparations, None), 15.0);
    // Without any forces both win as likely as not. A war costs 10 whoever wins.
    let peace = [Demands::default(); 2];
    let expected = 10.0 - 0.5 * wigan + 0.5 * 15.0;
    assert_close(world.explain_deal(WAR, 0, &peace, None), expected);
    let ours = [demands(&[CEDE_WIGAN]), Demands::default()];
    assert_close(world.explain_deal(WAR, 0, &ours, None), expected + wigan);
    let theirs = |out: Option<&mut Vec<_>>| world.explain_deal(WAR, 1, &ours, out);
    assert_close(theirs(None), 10.0 - 0.5 * wigan - 0.5 * 15.0);
    assert_explained(theirs(None), theirs);

    // Once Britain cannot lose, France saves only what the war would cost.
    raise(&mut world, BRITAIN, ARMY, 10);
    assert_close(world.explain_deal(WAR, 1, &ours, None), 10.0);
}

#[test]
fn a_war_that_follows_is_about_the_demands_of_both_sides() {
    let mut world = crisis(|_| {});
    order(&mut world, add(FRANCE, Demand::Reparations));
    let declare = |country| WorldCommand::DeclareWar { country, war: WAR };
    order(&mut world, declare(FRANCE));
    // Britain, which made the first demands, can give in to those of France.
    let country = BRITAIN;
    order(&mut world, WorldCommand::Concede { country, war: WAR });
    assert!(is_over(&world) && pays(&world, BRITAIN, FRANCE));
    assert_eq!(world.state().nodes.owner[WIGAN], Some(FRANCE));
}

#[test]
fn an_offer_that_nobody_signed_at_a_conference_ends_when_the_war_begins() {
    let mut world = crisis(|_| {});
    order(&mut world, add(FRANCE, Demand::Reparations));
    order(&mut world, confer(BRITAIN));
    order(&mut world, offer(BRITAIN, &[], &[Demand::Reparations]));
    let declare = |country| WorldCommand::DeclareWar { country, war: WAR };
    order(&mut world, declare(BRITAIN));
    assert!(at_war(&world));
    let late = world.submit(WorldCommand::AcceptPeace {
        country: FRANCE,
        war: WAR,
    });
    assert_eq!(late, Err(CommandRejection::NoOffer));
}
