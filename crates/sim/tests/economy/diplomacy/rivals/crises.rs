//! What rivals do between the first demands and the war.

use super::*;

const CEDE_WIGAN: Demand = Demand::Cession(WIGAN);

fn play(list: &[Demand]) -> WorldCommand {
    WorldCommand::StartPlay {
        country: BRITAIN,
        target: FRANCE,
        demands: demands(list),
    }
}

/// Everyone decides for themselves, and nobody drops demands out of fear.
fn unplayed() -> World {
    awake(|defs| {
        defs.scenario.player = None;
        defs.ai.statecraft.risk_of_war = 0.0;
    })
}

fn members(world: &World, side: usize) -> &[CountryId] {
    &world.state().diplomacy.wars[WAR].sides[side].members
}

#[test]
fn a_rival_helps_the_ally_who_calls_and_stays_out_of_the_quarrels_of_strangers() {
    for (pact, joins) in [(Some(Pact::Defense), true), (None, false)] {
        let mut world = awake(|defs| defs.ai.crises.talks_after_days = 1000);
        if let Some(pact) = pact {
            sign(&mut world, FRANCE, PRUSSIA, pact);
        }
        order(&mut world, play(&[CEDE_WIGAN]));
        // All charge each other the same tariffs, and nobody has any forces. The pact brings half
        // of its 20 points of relations and 40 for the call, and staying out is worth 40.
        let backing = |out: Option<&mut Vec<_>>| world.explain_backing(WAR, 1, PRUSSIA, out);
        assert_close(backing(None), if joins { 10.0 + 40.0 } else { 0.0 } - 40.0);
        assert_explained(backing(None), backing);
        run(&mut world, 7);
        assert_eq!(members(&world, 1).contains(&PRUSSIA), joins);
        assert_eq!(members(&world, 0), [BRITAIN]);
    }
}

#[test]
fn even_leaders_meet_after_three_weeks_and_sign_a_part_of_what_was_demanded() {
    let mut world = unplayed();
    for country in [BRITAIN, FRANCE] {
        raise(&mut world, country, ARMY, 10);
        raise(&mut world, country, SHIP, 20);
    }
    order(&mut world, play(&[CEDE_WIGAN, Demand::Reparations]));
    run(&mut world, 20);
    let phase = |world: &World| world.state().diplomacy.wars[WAR].phase;
    assert!(matches!(phase(&world), WarPhase::Play { .. }));
    let pays = |world: &World| {
        let mut treaties = world.state().diplomacy.in_force();
        treaties.any(|(_, treaty)| treaty.terms == TreatyTerms::Reparations)
    };
    let mut eve = world.clone();
    while phase(&world) != WarPhase::Over {
        assert!(!at_war(&world), "{:?}", world.state().log);
        eve = world.clone();
        run(&mut world, 1);
    }
    let ceded = world.state().nodes.owner[WIGAN] == Some(BRITAIN);
    assert!(ceded != pays(&world), "one of the two, and not both");
    let signed = [
        demands(&[if ceded {
            CEDE_WIGAN
        } else {
            Demand::Reparations
        }]),
        Demands::default(),
    ];
    for side in [0, 1] {
        assert!(eve.explain_deal(WAR, side, &signed, None) >= 0.0);
    }
}

#[test]
fn a_rival_that_is_stronger_than_the_one_who_threatens_it_makes_demands_too() {
    let mut world = unplayed();
    raise(&mut world, FRANCE, ARMY, 10);
    raise(&mut world, FRANCE, SHIP, 20);
    order(&mut world, play(&[CEDE_WIGAN]));
    run(&mut world, 7);
    let claims = &world.state().diplomacy.wars[WAR].sides[1].claims;
    assert_eq!(claims.len(), 1);
    assert_eq!(claims[0].by, FRANCE);
}

#[test]
fn a_rival_gives_up_what_its_leader_signed_away_only_if_it_could_not_keep_it_alone() {
    let port = Demand::TreatyPort(CAPE);
    for strong in [true, false] {
        let mut world = awake(|_| {});
        if strong {
            raise(&mut world, BRITAIN, ARMY, 10);
            raise(&mut world, BRITAIN, SHIP, 20);
        }
        order(&mut world, play(&[CEDE_WIGAN]));
        order(&mut world, join(PRUSSIA, FRANCE, None));
        for command in [
            WorldCommand::AddDemand {
                country: BRITAIN,
                war: WAR,
                demand: port,
            },
            WorldCommand::CallConference {
                country: BRITAIN,
                war: WAR,
            },
            WorldCommand::OfferDeal {
                country: BRITAIN,
                war: WAR,
                bargain: defs::Bargain {
                    asks: demands(&[port]),
                    grants: Demands::default(),
                },
            },
        ] {
            order(&mut world, command);
        }
        // France gives nothing up itself, and signs.
        let mut asked = false;
        for _ in 0..13 {
            run(&mut world, 1);
            if world.state().diplomacy.wars[WAR].deal.is_some() {
                asked = true;
                // Only Britain has forces, which is worth 40. Pride is 20, and a port 10.
                let agreement =
                    |out: Option<&mut Vec<_>>| world.explain_agreement(WAR, PRUSSIA, out);
                assert_close(
                    agreement(None),
                    if strong { 40.0 } else { 0.0 } - 20.0 - 10.0,
                );
                assert_explained(agreement(None), agreement);
            }
        }
        assert!(asked, "Prussia has to answer");
        let mut treaties = world.state().diplomacy.in_force();
        let has_port = treaties.any(|(_, t)| t.terms == TreatyTerms::TreatyPort(CAPE));
        assert_eq!(has_port, strong);
    }
}
