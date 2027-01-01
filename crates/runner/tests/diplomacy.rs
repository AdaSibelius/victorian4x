//! Projection of relations, treaties, wars, and colonies.

use std::path::Path;
use std::sync::Arc;

use defs::{
    load_defs, CountryId, Demand, Demands, Measure, Pact, Snapshot, TickSpeed, TreatyId, WarId,
    WarPhase, WorldCommand,
};
use runner::Projector;
use sim::World;

const BRITAIN: CountryId = CountryId(0);
const FRANCE: CountryId = CountryId(1);
const PRUSSIA: CountryId = CountryId(2);
const WAR: WarId = WarId(0);

/// The real scenario with rivals who do not mind the risk of a war.
fn reckless() -> World {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/north_atlantic");
    let mut defs = load_defs(&dir).expect("data/ is valid");
    defs.ai.statecraft.risk_of_war = 10.0;
    World::new(Arc::new(defs), 42)
}

fn project(world: &World) -> Snapshot {
    Projector::default().snapshot(world, TickSpeed::Pause, None)
}

fn run_until(world: &mut World, reached: impl Fn(&World) -> bool) {
    for _ in 0..3 * 365 {
        if reached(world) {
            return;
        }
        world.tick_day();
    }
    panic!("not in three years: {:?}", world.state().log);
}

fn assert_all_explained(snapshot: &Snapshot) {
    for (measure, figure) in snapshot.figures.iter() {
        let sum: f64 = figure.terms.iter().map(|term| term.amount).sum();
        let value = figure.value;
        assert!(value.is_finite(), "{measure:?}: {value}");
        assert!((sum - value).abs() < 0.01, "{measure:?}: {figure:?}");
    }
}

#[test]
fn a_play_a_war_and_its_peace_are_shown_with_numbers_that_add_up() {
    let mut world = reckless();
    let demandable = world.demandable(FRANCE, BRITAIN);
    let play = WorldCommand::StartPlay {
        country: FRANCE,
        target: BRITAIN,
        demands: Demands::new(&demandable[..1]).expect("it is one"),
    };
    assert_eq!(world.submit(play), Ok(()));
    let phase = |world: &World| world.state().diplomacy.wars.get(WAR).map(|war| war.phase);
    run_until(&mut world, |world| phase(world).is_some());
    let play = project(&world);
    assert_all_explained(&play);
    // 60 days, counted from the day the demands were made.
    assert_eq!(play.figures.value(Measure::PlayDays(WAR)).unwrap(), 60.0);
    let war = &world.state().diplomacy.wars[WAR];
    assert_eq!(play.wars[WAR].sides[0].claims, war.sides[0].claims);
    assert_eq!(play.wars[WAR].sides[0].members, war.sides[0].members);

    // Until the first node falls. Britain has no army, so the attackers get through.
    run_until(&mut world, |world| {
        !world.state().diplomacy.occupied.is_empty()
    });
    let fought = project(&world);
    assert_all_explained(&fought);
    let score = |side| {
        fought
            .figures
            .value(Measure::WarScore { war: WAR, side })
            .unwrap()
    };
    assert_eq!(score(0), world.explain_war_score(WAR, None));
    assert_eq!(score(1), -score(0));
    assert_eq!(fought.occupied, world.state().diplomacy.occupied);
    let missions = fought.formations.iter().filter(|row| row.mission.is_some());
    assert!(missions.count() > 0);
    let open = fought.fronts.ids().filter(|id| fought.fronts[*id].open);
    for front in open {
        let position = fought.figures.value(Measure::FrontPosition(front)).unwrap();
        assert_eq!(position, world.state().diplomacy.fronts[front].position);
        assert_eq!(fought.fronts[front].war, WAR);
    }

    run_until(&mut world, |world| phase(world) == Some(WarPhase::Over));
    let settled = project(&world);
    assert_all_explained(&settled);
    assert!(!settled
        .figures
        .value(Measure::PeaceAcceptance { war: WAR, side: 0 })
        .is_some());
}

#[test]
fn readiness_to_give_in_less_the_cost_of_each_demand_is_the_answer_to_all_of_them() {
    // The console adds these up while the player ticks demands; the simulation decides by the sum.
    let mut world = reckless();
    world.tick_day();
    let snapshot = project(&world);
    let (country, target) = (BRITAIN, FRANCE);
    let demandable = world.demandable(country, target);
    assert!(demandable.contains(&Demand::Reparations) && demandable.len() > 2);
    let mut expected = snapshot
        .figures
        .value(Measure::Submission { country, target })
        .unwrap();
    for demand in &demandable[..3] {
        let cost = Measure::DemandCost {
            country,
            target,
            demand: *demand,
        };
        expected -= snapshot.figures.value(cost).unwrap();
    }
    let demands = Demands::new(&demandable[..3]).expect("four fit");
    let all = world.explain_submission(country, target, &demands, None);
    assert!((all - expected).abs() < 0.01, "{all}, not {expected}");
}

#[test]
fn an_offer_shows_how_long_it_stands_and_what_the_other_side_makes_of_it() {
    let mut world = reckless();
    let (country, partner, pact) = (BRITAIN, PRUSSIA, Pact::Transit);
    let propose = WorldCommand::ProposePact {
        country,
        partner,
        pact,
    };
    assert_eq!(world.submit(propose), Ok(()));
    let days = |world: &World| {
        project(world)
            .figures
            .value(Measure::TreatyDays(TreatyId(0)))
            .unwrap()
    };
    world.tick_day();
    assert_eq!(days(&world), 60.0);
    world.tick_day();
    assert_eq!(days(&world), 59.0);
    let snapshot = project(&world);
    assert_eq!(snapshot.treaties[TreatyId(0)].countries, [BRITAIN, PRUSSIA]);
    let acceptance = Measure::PactAcceptance {
        country,
        partner,
        pact,
    };
    let expected = world.explain_treaty_acceptance(country, partner, pact, None);
    assert_eq!(snapshot.figures.value(acceptance).unwrap(), expected);
}
