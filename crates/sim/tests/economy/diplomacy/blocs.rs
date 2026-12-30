//! Spheres and customs unions: who may lead whom, and what that changes at the border and in war.

use defs::{Cause, Concert, PopId};
use sim::CommandRejection;

use super::*;

fn propose(country: CountryId, partner: CountryId, pact: Pact) -> WorldCommand {
    WorldCommand::ProposePact {
        country,
        partner,
        pact,
    }
}

/// Only the first of these countries are great powers, because they have armies.
fn powers(great: &[CountryId], change: impl FnOnce(&mut Defs)) -> World {
    let mut world = theater(|defs| {
        defs.diplomacy.crises.great_powers = great.len() as u32;
        defs.economy.freight.starting_tariff = 0.0;
        change(defs);
    });
    for country in great {
        raise(&mut world, *country, ARMY, 50);
    }
    let mut found = world.great_powers();
    found.sort_unstable();
    assert_eq!(found, great);
    world
}

#[test]
fn a_country_has_one_protector_and_belongs_to_one_customs_union() {
    let world = powers(&[BRITAIN, FRANCE], |_| {});
    let refused = |world: &World, list: &[(CountryId, CountryId)], pact, reason| {
        for &(country, partner) in list {
            let answer = world.clone().submit(propose(country, partner, pact));
            assert_eq!(answer, Err(reason), "{country:?} {partner:?}");
            assert!(!world.could_agree(country, partner, pact));
        }
    };
    let mut sphere = world.clone();
    sign(&mut sphere, BRITAIN, PRUSSIA, Pact::Protection);
    for (pair, reason) in [
        ((BRITAIN, FRANCE), CommandRejection::NeedsNoProtection),
        ((FRANCE, PRUSSIA), CommandRejection::HasPatron),
        ((PRUSSIA, FRANCE), CommandRejection::CannotProtect),
    ] {
        refused(&sphere, &[pair], Pact::Protection, reason);
    }

    let mut union = world;
    sign(&mut union, BRITAIN, PRUSSIA, Pact::CustomsUnion);
    let others = [(FRANCE, PRUSSIA), (PRUSSIA, FRANCE), (FRANCE, BRITAIN)];
    let reason = CommandRejection::InAUnion;
    refused(&union, &others, Pact::CustomsUnion, reason);
    submit(&mut union, propose(BRITAIN, FRANCE, Pact::CustomsUnion));
}

/// Tariffs on coal of 10% of Britain on France, and 30% of all others.
fn rates(world: &World) -> [[f64; 2]; 3] {
    let pairs = [[BRITAIN, PRUSSIA], [PRUSSIA, FRANCE], [BRITAIN, FRANCE]];
    pairs.map(|[a, b]| {
        [[a, b], [b, a]].map(|[importer, partner]| {
            let explain =
                |out: Option<&mut Vec<_>>| world.explain_tariff_rate(importer, partner, COAL, out);
            assert_explained(explain(None), explain);
            explain(None)
        })
    })
}

fn charging() -> World {
    let mut world = powers(&[BRITAIN], |defs| {
        defs.economy.freight.starting_tariff = 0.3;
    });
    let tariff = WorldCommand::SetTariff {
        country: BRITAIN,
        partner: FRANCE,
        good: COAL,
        permille: 100,
    };
    order(&mut world, tariff);
    assert_eq!(rates(&world), [[0.3, 0.3], [0.3, 0.3], [0.1, 0.3]]);
    world
}

#[test]
fn a_customs_union_charges_nothing_inside_and_what_its_leader_charges_outside() {
    let mut world = charging();
    let union = sign(&mut world, BRITAIN, PRUSSIA, Pact::CustomsUnion);
    // Prussia charges France what Britain does, and France charges both what it always did.
    assert_eq!(rates(&world), [[0.0, 0.0], [0.1, 0.3], [0.1, 0.3]]);
    // diplomacy.ron: a trade pact takes off 50%, and the leader signs it for the members.
    sign(&mut world, BRITAIN, FRANCE, Pact::Trade);
    assert_eq!(rates(&world), [[0.0, 0.0], [0.05, 0.3], [0.05, 0.15]]);
    let leave = WorldCommand::EndTreaty {
        country: PRUSSIA,
        treaty: union,
    };
    order(&mut world, leave);
    assert_eq!(rates(&world), [[0.3, 0.3], [0.3, 0.3], [0.05, 0.15]]);
}

#[test]
fn a_protector_pays_lower_tariffs_on_top_of_a_trade_pact() {
    let mut world = charging();
    sign(&mut world, BRITAIN, PRUSSIA, Pact::Protection);
    // diplomacy.ron: Prussia spares it 40%, and a trade pact takes off half of the rest.
    let [ours, theirs] = rates(&world)[0];
    assert_close(ours, 0.3);
    assert_close(theirs, 0.18);
    sign(&mut world, BRITAIN, PRUSSIA, Pact::Trade);
    let [ours, theirs] = rates(&world)[0];
    assert_close(ours, 0.15);
    assert_close(theirs, 0.09);
}

#[test]
fn forces_of_the_protector_are_welcome_but_not_the_other_way_round() {
    let mut world = powers(&[BRITAIN], |_| {});
    let ours = raise(&mut world, BRITAIN, ARMY, 1);
    let theirs = raise(&mut world, FRANCE, ARMY, 1);
    let stranger = Err(CommandRejection::NotInControl);
    assert_eq!(world.submit(send(BRITAIN, ours, PARIS)), stranger);
    sign(&mut world, BRITAIN, FRANCE, Pact::Protection);
    assert_eq!(world.submit(send(BRITAIN, ours, PARIS)), Ok(()));
    assert_eq!(world.submit(send(FRANCE, theirs, LONDON)), stranger);
}

#[test]
fn a_protector_is_called_when_others_make_demands_and_loses_the_country_if_it_stays_away() {
    let play = |country, target| WorldCommand::StartPlay {
        country,
        target,
        demands: demands(&[Demand::Reparations]),
    };
    let mut world = powers(&[BRITAIN], |_| {});
    let treaty = sign(&mut world, BRITAIN, FRANCE, Pact::Protection);
    let bound = Err(CommandRejection::BoundByTreaty);
    assert_eq!(world.submit(play(BRITAIN, FRANCE)), bound);
    assert_eq!(world.submit(play(FRANCE, BRITAIN)), bound);
    let called = |world: &World, side: usize| {
        let sides = &world.state().diplomacy.wars[WAR].sides;
        sides[side].called.contains(&BRITAIN)
    };
    // It helps a country in need, and not one that looks for trouble.
    let mut theirs = world.clone();
    order(&mut theirs, play(FRANCE, PRUSSIA));
    assert!(!called(&theirs, 0));
    order(&mut world, play(PRUSSIA, FRANCE));
    assert!(called(&world, 1));

    let mut helped = world.clone();
    order(&mut helped, join(BRITAIN, FRANCE, None));
    let members = &helped.state().diplomacy.wars[WAR].sides[1].members;
    assert_eq!(members, &[FRANCE, BRITAIN]);
    let country = BRITAIN;
    order(&mut world, WorldCommand::RefuseCall { country, war: WAR });
    assert!(!world.state().diplomacy.treaties[treaty].is_in_force());
}

#[test]
fn blocs_are_worth_more_to_neighbors_and_to_the_weak() {
    // What the two earn does not count here, but in the test below.
    let mut world = powers(&[BRITAIN], |defs| defs.diplomacy.blocs.self_reliance = 0.0);
    let asked = |world: &World, pact, partner| {
        let explain =
            |out: Option<&mut Vec<_>>| world.explain_treaty_acceptance(BRITAIN, partner, pact, out);
        assert_explained(explain(None), explain);
        explain(None)
    };
    let wish = |world: &World, pact, partner| {
        let explain =
            |out: Option<&mut Vec<_>>| world.explain_bloc_wish(BRITAIN, partner, pact, out);
        assert_explained(explain(None), explain);
        explain(None)
    };
    // diplomacy.ron: 30 points against it, 20 for all the forces of both, and 15 for a neighbor.
    assert_close(asked(&world, Pact::Protection, FRANCE), -30.0 + 20.0 + 15.0);
    assert_close(wish(&world, Pact::Protection, FRANCE), 15.0 - 10.0);
    let before = asked(&world, Pact::CustomsUnion, FRANCE);
    sign(&mut world, BRITAIN, FRANCE, Pact::Protection);
    // 15 points for being protected already, and half of the 10 points of relations.
    let after = asked(&world, Pact::CustomsUnion, FRANCE);
    assert!((after - before - 20.0).abs() < 0.1, "{before} {after}");
    // Only a sea lane leads to the Cape, and Britain protects one country already.
    let next = wish(&world, Pact::Protection, PRUSSIA);
    assert_close(next, 5.0 - 10.0 - 6.0);
    // No lane joins Paris and the Cape.
    let mut terms = Vec::new();
    world.explain_treaty_acceptance(FRANCE, PRUSSIA, Pact::CustomsUnion, Some(&mut terms));
    let near = Cause::Concert(Concert::Neighbors);
    assert!(terms.iter().all(|term| term.cause != near), "{terms:?}");
}

#[test]
fn a_country_that_earns_much_itself_wants_no_protector() {
    let asked = |weight| {
        let world = powers(&[BRITAIN], |defs| {
            defs.diplomacy.blocs.self_reliance = weight;
        });
        let pops = &world.state().pops;
        let wages = |country| {
            let ours = |pop: &PopId| world.state().nodes.owner[pops.node[*pop]] == Some(country);
            let ours = pops.node.ids().filter(ours);
            ours.map(|pop| pops.employed[pop] * pops.wage[pop])
                .sum::<f64>()
        };
        let own = wages(FRANCE) / (wages(FRANCE) + wages(BRITAIN));
        let points = world.explain_treaty_acceptance(BRITAIN, FRANCE, Pact::Protection, None);
        (points, own)
    };
    let ((without, own), (with, _)) = (asked(0.0), asked(40.0));
    assert!(own > 0.01, "{own}");
    assert!((without - with - 40.0 * own).abs() < 1e-6, "{with} {own}");
}

/// Everyone decides for themselves, and nobody has money or thinks of war.
fn unplayed(change: impl FnOnce(&mut Defs)) -> World {
    powers(&[BRITAIN, FRANCE], |defs| {
        defs.ai.enabled = true;
        defs.ai.industry.reserve_weeks = 1e9;
        defs.ai.statecraft.risk_of_war = 1000.0;
        defs.scenario.player = None;
        change(defs);
    })
}

fn protected(world: &World) -> Vec<[CountryId; 2]> {
    let treaties = world.state().diplomacy.in_force();
    let protected = treaties.filter(|(_, t)| t.terms == TreatyTerms::Pact(Pact::Protection));
    protected.map(|(_, treaty)| treaty.countries).collect()
}

#[test]
fn rivals_protect_weak_neighbors() {
    let mut world = unplayed(|defs| {
        defs.ai.statecraft.proposal_months = 1;
        defs.diplomacy.blocs.self_reliance = 0.0;
        defs.diplomacy.blocs.overseas_neighbors = 15.0;
    });
    run(&mut world, 200);
    assert!(protected(&world).contains(&[BRITAIN, PRUSSIA]));
}

#[test]
fn a_rival_with_two_offers_of_protection_takes_the_better_one() {
    let mut world = unplayed(|defs| {
        defs.diplomacy.blocs.protection.appeal = 0.0;
        defs.diplomacy.blocs.self_reliance = 0.0;
        defs.diplomacy.blocs.neighbors = 0.0;
        defs.diplomacy.blocs.overseas_neighbors = 0.0;
        // Nobody else offers anything.
        defs.diplomacy.blocs.burden = 1000.0;
    });
    // Both are infinitely stronger than Prussia, which likes Britain more.
    sign(&mut world, BRITAIN, PRUSSIA, Pact::Transit);
    for country in [FRANCE, BRITAIN] {
        submit(&mut world, propose(country, PRUSSIA, Pact::Protection));
    }
    run(&mut world, 32);
    assert_eq!(protected(&world), [[BRITAIN, PRUSSIA]]);
}
