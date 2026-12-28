//! What peace costs, who has to sign it, and what changes hands.

use defs::{Cause, Posting};
use sim::CommandRejection;

use super::*;

const CEDE_WIGAN: [Demand; 1] = [Demand::Cession(WIGAN)];

fn offer(country: CountryId, list: &[Demand]) -> WorldCommand {
    WorldCommand::OfferPeace {
        country,
        war: WAR,
        demands: demands(list),
    }
}

fn accept(country: CountryId) -> WorldCommand {
    WorldCommand::AcceptPeace { country, war: WAR }
}

/// A war for Wigan that Britain has occupied.
pub fn wigan_occupied(change: impl FnOnce(&mut Defs)) -> World {
    let mut world = theater(change);
    let army = raise(&mut world, BRITAIN, ARMY, 30);
    war_for(&mut world, &CEDE_WIGAN);
    let front = front_at(&world, WIGAN);
    order(&mut world, assign(BRITAIN, army, Mission::Front(front)));
    run(&mut world, 60);
    assert_eq!(world.state().holder(WIGAN), Some(BRITAIN));
    world
}

#[test]
fn occupation_and_war_goals_make_the_score_and_the_score_pays_for_demands() {
    let world = wigan_occupied(|_| {});
    let mut terms = Vec::new();
    let score = world.explain_war_score(WAR, Some(&mut terms));
    let of = |cause| {
        let term = terms.iter().find(|term| term.cause == cause);
        term.map_or(0.0, |term| term.amount)
    };
    let people = |node| -> f64 {
        let pops = &world.state().pops;
        let here = pops.node.ids().filter(|pop| pops.node[*pop] == node);
        here.map(|pop| pops.size[pop]).sum()
    };
    let share = people(WIGAN) / (people(WIGAN) + people(PARIS));
    assert_close(of(Cause::Occupied(WIGAN)), 100.0 * share);
    assert_eq!(of(Cause::WarGoal(WIGAN)), 20.0);
    assert_explained(score, |out| world.explain_war_score(WAR, out));

    let wants = demands(&CEDE_WIGAN);
    let acceptance = world.explain_peace_acceptance(WAR, 1, &wants, None);
    let WarPhase::Fought { since } = world.state().diplomacy.wars[WAR].phase else {
        panic!("the war goes on");
    };
    let months = (world.state().days_elapsed - since) as f64 / 30.0;
    assert_close(acceptance, score - 100.0 * share + months);
    let peace = |out: Option<&mut Vec<_>>| world.explain_peace_acceptance(WAR, 1, &wants, out);
    assert_explained(acceptance, peace);
}

#[test]
fn an_offer_waits_for_the_other_leader_to_sign() {
    let mut world = wigan_occupied(|_| {});
    let early = Err(CommandRejection::NoOffer);
    assert_eq!(world.submit(accept(FRANCE)), early);
    let not_theirs = Err(CommandRejection::NotTheirs);
    let london = [Demand::Cession(LONDON)];
    assert_eq!(world.submit(offer(BRITAIN, &london)), not_theirs);
    order(&mut world, offer(BRITAIN, &CEDE_WIGAN));
    run(&mut world, 10);
    assert!(at_war(&world), "France does not have to sign yet");
    assert_eq!(world.submit(accept(BRITAIN)), early);
    order(&mut world, accept(FRANCE));
    assert_eq!(world.state().nodes.owner[WIGAN], Some(BRITAIN));
    assert!(!at_war(&world));
    let over = Err(CommandRejection::UnknownWar);
    assert_eq!(world.submit(accept(FRANCE)), over);
}

#[test]
fn a_beaten_country_cannot_refuse_terms_that_its_losses_cover() {
    let mut world = wigan_occupied(|defs| defs.diplomacy.peace.occupation = 400.0);
    assert!(world.explain_war_score(WAR, None) > 75.0);
    // More than the score covers may still be refused.
    let dear = |defs: &mut Defs| {
        defs.diplomacy.peace.occupation = 400.0;
        defs.diplomacy.peace.cession = 1000.0;
    };
    let mut greedy = wigan_occupied(dear);
    order(&mut greedy, offer(BRITAIN, &CEDE_WIGAN));
    assert!(at_war(&greedy));
    order(&mut world, offer(BRITAIN, &CEDE_WIGAN));
    assert!(!at_war(&world));
    assert_eq!(world.state().nodes.owner[WIGAN], Some(BRITAIN));
}

#[test]
fn a_white_peace_returns_everything_and_everyone() {
    let mut world = wigan_occupied(|_| {});
    let army = FormationId(0);
    submit(&mut world, send(BRITAIN, army, WIGAN));
    run(&mut world, 30);
    let taxed = |world: &World, country| {
        let ledger = &world.state().countries.ledger[country];
        let here = |pop: defs::PopId| world.state().pops.node[pop] == WIGAN;
        let mut from = ledger.sources.keys();
        from.any(|(_, source)| matches!(source, sim::Source::Pop(pop) if here(*pop)))
    };
    assert!(!taxed(&world, FRANCE) && !taxed(&world, BRITAIN));
    order(&mut world, offer(FRANCE, &[]));
    order(&mut world, accept(BRITAIN));
    let state = world.state();
    assert_eq!(state.governor(WIGAN), Some(FRANCE));
    assert!(state.diplomacy.fronts.iter().all(|front| !front.open));
    let voyage = state.forces.formations.voyage[army];
    assert_eq!(voyage.map(|voyage| voyage.to), Some(LONDON));
    run(&mut world, 7);
    assert!(taxed(&world, FRANCE));
}

#[test]
fn a_ceded_node_leaves_nothing_of_its_old_owner_behind() {
    let mut world = theater(|defs| {
        // An order that is never finished.
        defs.components[ComponentId(5)].cost = vec![amount(GRAIN, 1e6)];
    });
    let mine = building_of(&world, WIGAN, COAL_MINE);
    let designs = &world.state().forces.designs;
    let army = designs
        .country
        .ids()
        .find(|id| designs.country[*id] == FRANCE && designs.parts[*id] == army());
    let units = WorldCommand::OrderUnits {
        country: FRANCE,
        building: mine,
        design: army.expect("France saved it"),
        count: 1,
    };
    order(&mut world, units);
    assert_eq!(world.state().forces.yards[&mine].len(), 1);
    order(
        &mut world,
        WorldCommand::StartPlay {
            country: BRITAIN,
            target: FRANCE,
            demands: demands(&CEDE_WIGAN),
        },
    );
    let country = FRANCE;
    order(&mut world, WorldCommand::Concede { country, war: WAR });
    let state = world.state();
    assert_eq!(state.nodes.owner[WIGAN], Some(BRITAIN));
    assert!(!state.forces.yards.contains_key(&mine));
    // Its people count in British politics from the first day.
    let standing = &state.countries.standing[BRITAIN];
    let mut backers = standing.iter().flat_map(|group| group.backing.keys());
    assert!(backers.any(|pop| state.pops.node[*pop] == WIGAN));
    let build = |country| WorldCommand::Build {
        country,
        node: WIGAN,
        building: COAL_MINE,
    };
    assert_eq!(world.submit(build(BRITAIN)), Ok(()));
    let refused = Err(CommandRejection::NotInControl);
    assert_eq!(world.submit(build(FRANCE)), refused);
}

#[test]
fn reparations_pass_a_tenth_of_the_income_tax_to_the_winner_for_five_years() {
    let mut world = theater(|_| {});
    order(
        &mut world,
        WorldCommand::StartPlay {
            country: BRITAIN,
            target: FRANCE,
            demands: demands(&[Demand::Reparations]),
        },
    );
    let country = FRANCE;
    order(&mut world, WorldCommand::Concede { country, war: WAR });
    weeks(&mut world, 1);
    let line = |world: &World, country, other| {
        let mut terms = Vec::new();
        world.explain_posting(country, Posting::IncomeTax, Some(&mut terms));
        let ours = |term: &&defs::Term| term.cause == Cause::Reparations(other);
        let found = terms.iter().find(ours).map(|term| term.amount);
        let people = terms.iter().filter(|term| !ours(term));
        (found, people.map(|term| term.amount).sum::<f64>())
    };
    let (paid, taxed) = line(&world, FRANCE, BRITAIN);
    let paid = paid.expect("France pays");
    assert_close(paid, -0.1 * taxed);
    assert!(paid < 0.0);
    assert_eq!(line(&world, BRITAIN, FRANCE).0, Some(-paid));
    weeks(&mut world, 260);
    assert_eq!(line(&world, FRANCE, BRITAIN).0, None);
}

#[test]
fn a_treaty_port_takes_goods_without_duty_and_receives_fleets() {
    let mut world = theater(|defs| defs.economy.freight.starting_tariff = 0.5);
    let fleet = raise(&mut world, BRITAIN, SHIP, 1);
    order(
        &mut world,
        WorldCommand::StartPlay {
            country: BRITAIN,
            target: FRANCE,
            demands: demands(&[Demand::TreatyPort(PARIS)]),
        },
    );
    let country = FRANCE;
    order(&mut world, WorldCommand::Concede { country, war: WAR });
    let treaties = &world.state().diplomacy.treaties;
    let port = treaties
        .ids()
        .find(|id| treaties[*id].terms == TreatyTerms::TreatyPort(PARIS));
    let port = port.expect("France granted it");
    order(&mut world, send(BRITAIN, fleet, PARIS));
    run(&mut world, 10);
    assert_eq!(world.state().forces.formations.node[fleet], PARIS);
    let end = |country| WorldCommand::EndTreaty {
        country,
        treaty: port,
    };
    let bound = Err(CommandRejection::UnknownTreaty);
    assert_eq!(world.submit(end(FRANCE)), bound);
    order(&mut world, end(BRITAIN));
    let voyage = world.state().forces.formations.voyage[fleet];
    assert_eq!(voyage.map(|voyage| voyage.to), Some(LONDON));
}

#[test]
fn no_country_can_lose_a_war_by_more_than_everything() {
    let world = wigan_occupied(|defs| defs.diplomacy.peace.occupation = 1000.0);
    let mut terms = Vec::new();
    assert_eq!(world.explain_war_score(WAR, Some(&mut terms)), 100.0);
    assert_eq!(terms.last().map(|term| term.cause), Some(Cause::Limit));
    assert_explained(100.0, |out| world.explain_war_score(WAR, out));
}

#[test]
fn goods_of_the_winner_enter_a_treaty_port_free_of_duty() {
    let mut world = theater(|defs| {
        defs.professions[CLERKS].basic_needs = vec![amount(COAL, 1.0)];
        defs.economy.population.savings_weeks = 500.0;
        for mode in defs.link_modes.iter_mut() {
            mode.cost_per_ton_km = 1e-5;
        }
    });
    // Pounds of duty on each shipment that leaves London for Paris in eight weeks.
    let duties = |world: &mut World| {
        let mut pounds = Vec::new();
        for _ in 0..56 {
            world.tick_day();
            let state = world.state();
            let shipments = state.shipments.iter();
            let sent = shipments.filter(|s| s.departed == state.days_elapsed);
            let abroad = sent.filter(|s| (s.from, s.to) == (LONDON, PARIS));
            pounds.extend(abroad.filter_map(|s| s.duty).map(|duty| duty.pounds));
        }
        pounds
    };
    let before = duties(&mut world.clone());
    assert!(!before.is_empty() && before.iter().all(|pounds| *pounds > 0.0));
    let country = BRITAIN;
    let play = WorldCommand::StartPlay {
        country,
        target: FRANCE,
        demands: demands(&[Demand::TreatyPort(PARIS)]),
    };
    order(&mut world, play);
    let country = FRANCE;
    order(&mut world, WorldCommand::Concede { country, war: WAR });
    let after = duties(&mut world);
    assert!(!after.is_empty() && after.iter().all(|pounds| *pounds == 0.0));
}
