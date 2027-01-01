//! What rivals sign, whom they threaten, and when they give in.

use defs::Cause;

use super::*;

/// Demands follow on the first of February if they are worth 30 points of risk: nobody waits for a
/// better day.
fn bold(defs: &mut Defs) {
    defs.ai.statecraft.proposal_months = 1;
    defs.ai.statecraft.risk_of_war = 30.0;
    defs.ai.statecraft.peace_weight = 0.0;
}

/// Ten French armies, and the ships that carry them.
fn raise_landing(world: &mut World) {
    raise(world, FRANCE, ARMY, 10);
    raise(world, FRANCE, SHIP, 20);
}

fn play(country: CountryId, target: CountryId, list: &[Demand]) -> WorldCommand {
    WorldCommand::StartPlay {
        country,
        target,
        demands: demands(list),
    }
}

#[test]
fn a_rival_signs_what_it_gains_from_and_turns_down_the_rest() {
    let mut world = awake(|_| {});
    let offers = [Pact::Trade, Pact::Alliance];
    for pact in offers {
        let acceptance = world.explain_treaty_acceptance(BRITAIN, FRANCE, pact, None);
        assert_eq!(acceptance >= 0.0, pact == Pact::Trade, "{acceptance}");
        let (country, partner) = (BRITAIN, FRANCE);
        submit(
            &mut world,
            WorldCommand::ProposePact {
                country,
                partner,
                pact,
            },
        );
    }
    // Day 31 is 1 February.
    run(&mut world, 23);
    let phase = |world: &World, treaty| world.state().diplomacy.treaties[treaty].phase;
    for treaty in [TreatyId(0), TreatyId(1)] {
        let waiting = matches!(phase(&world, treaty), TreatyPhase::Proposed { .. });
        assert!(waiting, "nobody answers before the first of the month");
    }
    run(&mut world, 1);
    let signed = TreatyPhase::InForce { until: None };
    assert_eq!(phase(&world, TreatyId(0)), signed);
    assert_eq!(phase(&world, TreatyId(1)), TreatyPhase::Over);
}

/// How often Prussia has offered Britain this pact so far.
fn offers(world: &World, pact: Pact) -> usize {
    let treaties = world.state().diplomacy.treaties.iter();
    let offered = treaties.filter(|treaty| {
        treaty.terms == TreatyTerms::Pact(pact) && treaty.countries == [PRUSSIA, BRITAIN]
    });
    offered.count()
}

#[test]
fn a_refused_offer_is_repeated_only_when_the_rival_wants_the_pact_clearly_more() {
    let mut world = awake(|defs| defs.ai.statecraft.repeat_offer_at = 9.0);
    // Prussia wants the pact for 5 points of appeal, less half of the 4 points of relations that
    // tariffs of 10% cost: 3 points. Britain never answers.
    let wish = |world: &World| world.explain_treaty_acceptance(BRITAIN, PRUSSIA, Pact::Trade, None);
    assert_close(wish(&world), 3.0);
    run(&mut world, 3 * 365);
    assert_eq!(offers(&world, Pact::Trade), 1);
    // A right of transit is worth 5 points of relations, half of which count: not enough to ask again.
    sign(&mut world, BRITAIN, PRUSSIA, Pact::Transit);
    assert_close(wish(&world), 5.5);
    run(&mut world, 365);
    assert_eq!(offers(&world, Pact::Trade), 1);
    // A defensive pact is worth 20 more.
    sign(&mut world, BRITAIN, PRUSSIA, Pact::Defense);
    assert_close(wish(&world), 15.5);
    run(&mut world, 365);
    assert_eq!(offers(&world, Pact::Trade), 2);
}

#[test]
fn a_threat_grows_with_strength_bad_relations_and_years_of_peace() {
    let mut world = awake(|_| {});
    let threat = |world: &World| world.explain_threat(FRANCE, BRITAIN, None);
    // Tariffs of 10% both ways cost 40 * 0.1 = 4 points of relations, which make 6 of threat.
    // Nobody has any forces, and war is a risk of 60.
    assert_close(threat(&world), 6.0 - 60.0);
    // An army that no ship can carry across the Channel threatens nobody there.
    raise(&mut world, FRANCE, ARMY, 10);
    assert_close(threat(&world), 6.0 - 60.0);
    raise(&mut world, FRANCE, SHIP, 20);
    assert_close(threat(&world), 40.0 + 6.0 - 60.0);
    // Two years and a month later: 3 points for each year.
    while world.state().date < defs::Date::new(1838, 2, 1).expect("valid date") {
        run(&mut world, 1);
    }
    assert_close(threat(&world), 40.0 + 6.0 - 60.0 + 3.0 * 25.0 / 12.0);
    let explain = |out: Option<&mut Vec<_>>| world.explain_threat(FRANCE, BRITAIN, out);
    assert_explained(threat(&world), explain);
}

#[test]
fn a_great_power_threatens_one_that_is_none_more_than_another_great_power() {
    let [among_great, by_the_only_one] = [3, 1].map(|great_powers| {
        let mut world = awake(|defs| defs.diplomacy.crises.great_powers = great_powers);
        raise(&mut world, FRANCE, ARMY, 10);
        raise(&mut world, FRANCE, SHIP, 20);
        assert_eq!(world.great_powers().len(), great_powers as usize);
        assert!(world.great_powers().contains(&FRANCE));
        world.explain_threat(FRANCE, BRITAIN, None)
    });
    assert_close(by_the_only_one - among_great, 12.0);
}

#[test]
fn allies_who_would_come_to_help_deter_a_rival() {
    // All armies are overseas and have ships, and neither distance nor guns at sea count.
    let mut world = awake(|defs| {
        defs.diplomacy.crises.days_for_half = 1e9;
        defs.diplomacy.crises.fleets_on_land = 0.0;
    });
    for (country, armies) in [(FRANCE, 10), (BRITAIN, 30)] {
        raise(&mut world, country, ARMY, armies);
        raise(&mut world, country, SHIP, 2 * armies);
    }
    run(&mut world, 7);
    let strength = |world: &World| {
        let mut terms = Vec::new();
        world.explain_threat(FRANCE, PRUSSIA, Some(&mut terms));
        let found = terms.iter().find(|t| t.cause == Cause::MilitaryStrength);
        found.expect("strength always counts").amount
    };
    assert_close(strength(&world), 40.0);
    // A day later, so that the sides stay as they are when Prussia answers.
    let sworn = {
        let mut sworn = world.clone();
        sign(&mut sworn, BRITAIN, PRUSSIA, Pact::Defense);
        sworn
    };
    // 10 against 30: -20 of 40.
    let deterred = strength(&sworn);
    assert!((deterred + 20.0).abs() < 1.0, "{deterred}");
}

#[test]
fn a_strong_rival_makes_demands_and_only_that_is_news_to_the_player() {
    let mut unarmed = awake(bold);
    run(&mut unarmed, 200);
    assert!(unarmed.state().diplomacy.wars.is_empty());

    let mut world = awake(bold);
    raise_landing(&mut world);
    let news = (0..60).find_map(|_| world.tick_day());
    assert_eq!(news, Some(Interrupt::DemandsMade(WAR)));
    assert_eq!(world.state().days_elapsed, 31);
    let war = &world.state().diplomacy.wars[WAR];
    assert_eq!(war.side_of(FRANCE), Some(0));
    // The only British node across the border is the capital, which nobody can demand.
    let aims = demands(&[Demand::TreatyPort(LONDON), Demand::Reparations]);
    assert_eq!(war.sides[0].demands(), aims);
    // What Prussia and France agree on is in the log, but no reason to stop the clock.
    let signed = |event| matches!(event, Interrupt::PactSigned(_));
    for _ in 0..58 {
        let news = world.tick_day();
        assert!(!news.is_some_and(signed), "{news:?}");
    }
}

#[test]
fn demands_are_told_before_a_colony_that_was_founded_on_the_same_day() {
    let claims_after = |head_start_months| {
        scenario(42, |defs| {
            defs.ai.statecraft.risk_of_war = 10.0;
            defs.ai.colonies.head_start_months = head_start_months;
        })
    };
    let is_demand = |event| matches!(event, Interrupt::DemandsMade(_));
    let mut world = claims_after(1000);
    let start = world.state().date.months();
    // News are the demands made of Britain, and not those on other countries.
    let told = (0..3 * 365).any(|_| world.tick_day().is_some_and(is_demand));
    assert!(told, "nobody demands anything of Britain");
    let (day, date) = (world.state().days_elapsed, world.state().date);

    let months = u32::try_from(date.months() - start).expect("time goes on");
    let mut world = claims_after(months);
    for _ in 1..day {
        world.tick_day();
    }
    let logged = world.state().log.len();
    let news = world.tick_day();
    let first = world.state().log[logged].interrupt;
    assert!(
        matches!(first, Interrupt::FrontierClaimed { .. }),
        "{first:?}"
    );
    assert!(news.is_some_and(is_demand), "{news:?}");
}

#[test]
fn a_rival_gives_in_when_the_demands_are_worth_less_than_the_danger() {
    // Without an army of its own, France is 40 - 20 = 20 points ready to give in. Reparations cost
    // it 15, and Wigan 100 for all its people, of whom more than a tenth live there.
    for (list, gives_in) in [
        (vec![Demand::Reparations], true),
        (vec![Demand::Reparations, Demand::Cession(WIGAN)], false),
    ] {
        let mut world = awake(|_| {});
        raise(&mut world, BRITAIN, ARMY, 10);
        order(&mut world, play(BRITAIN, FRANCE, &list));
        let explain = |out: Option<&mut Vec<_>>| {
            world.explain_submission(BRITAIN, FRANCE, &demands(&list), out)
        };
        let submission = explain(None);
        let cost = |demand: &Demand| world.explain_demand_cost(BRITAIN, FRANCE, *demand, None);
        let cost: f64 = list.iter().map(cost).sum();
        assert_close(submission, 20.0 - cost);
        assert_eq!(submission >= 0.0, gives_in, "{submission}");
        assert_explained(submission, explain);
        run(&mut world, 30);
        let settled = happened(&world, |e| e == Interrupt::PeaceSigned(WAR));
        assert_eq!(settled, gives_in);
        let mut treaties = world.state().diplomacy.in_force();
        let pays = treaties.any(|(_, treaty)| treaty.terms == TreatyTerms::Reparations);
        assert_eq!(pays, gives_in);
    }
}

#[test]
fn a_rival_drops_its_demands_when_the_other_side_arms() {
    let mut world = awake(bold);
    raise_landing(&mut world);
    await_event(&mut world, 60, |e| e == Interrupt::DemandsMade(WAR));
    raise(&mut world, BRITAIN, ARMY, 200);
    // Its first day of supplies.
    run(&mut world, 1);
    assert!(world.explain_threat(FRANCE, BRITAIN, None) < 0.0);
    // Before the 60 days of the play are over.
    await_event(&mut world, 40, |e| e == Interrupt::PeaceSigned(WAR));
    assert!(!happened(&world, |e| e == Interrupt::WarDeclared(WAR)));
    let mut treaties = world.state().diplomacy.in_force();
    let granted = |terms| matches!(terms, TreatyTerms::Reparations | TreatyTerms::TreatyPort(_));
    assert!(!treaties.any(|(_, treaty)| granted(treaty.terms)));
}
