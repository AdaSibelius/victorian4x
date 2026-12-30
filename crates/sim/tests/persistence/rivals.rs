//! Countries that act on their own, in saves, and what saves from before them gain.

use std::sync::Arc;

use defs::{AiDef, CountryId, Demand, Demands, Interrupt, NodeId, TreatyId, WarId, WorldCommand};
use sim::{TreatyTerms, WarPhase, World};

use crate::campaign::FRANCE;
use crate::common::{run, BRITAIN};
use crate::warring::warring_defs;

/// `rival_campaign()`, written when saves were at version 8. Never regenerate it.
const SAVE_V8: &[u8] = include_bytes!("../fixtures/save_v8.bin");
const SAVE_V7: &[u8] = include_bytes!("../fixtures/save_v7.bin");

const PRUSSIA: CountryId = CountryId(2);
const WIGAN: NodeId = NodeId(1);

/// 300 days in which Britain does nothing. France raises an army, signs a trade pact with Prussia,
/// and goes to war with Britain, because here no country minds the risk of a war.
pub fn rival_campaign() -> World {
    let mut defs = (*warring_defs()).clone();
    defs.ai.enabled = true;
    defs.ai.industry.reserve_weeks = 0.0;
    defs.ai.statecraft.risk_of_war = 0.0;
    for country in defs.scenario.countries.iter_mut() {
        country.treasury = 1e6;
    }
    let mut world = World::new(Arc::new(defs), 42);
    run(&mut world, 300);
    world
}

#[test]
fn a_version_8_save_loads_with_its_rivals_and_the_war_they_began() {
    let mut world = World::load(SAVE_V8).expect("version 8 saves stay readable");
    assert!(world.defs().ai.enabled);
    assert_eq!(world.defs().ai.statecraft.risk_of_war, 0.0);
    assert_eq!(world.defs().ai.colonies.head_start_months, 24);
    let state = world.state();
    assert_eq!((state.days_elapsed, state.seed), (300, 42));
    // Everything in it is their own doing.
    assert!(state.commands.is_empty());
    let pact = Interrupt::PactSigned(TreatyId(1));
    assert!(state.log.iter().any(|entry| entry.interrupt == pact));
    assert_eq!(
        state.diplomacy.treaties[TreatyId(1)].countries,
        [PRUSSIA, FRANCE]
    );
    let war = &state.diplomacy.wars[WarId(0)];
    assert_eq!(war.side_of(FRANCE), Some(0));
    // Demands of 1 August, day 213, and war 60 days later.
    assert_eq!(war.phase, WarPhase::Fought { since: 273 });
    let demands = [Demand::TreatyPort(WIGAN), Demand::Reparations];
    assert_eq!(Some(war.sides[0].demands()), Demands::new(&demands));

    let (country, war) = (BRITAIN, WarId(0));
    let concede = WorldCommand::Concede { country, war };
    assert_eq!(world.submit(concede), Ok(()));
    run(&mut world, 1);
    let state = world.state();
    let last = state.log.last().map(|entry| entry.interrupt);
    assert_eq!(last, Some(Interrupt::PeaceSigned(war)));
    let mut treaties = state.diplomacy.in_force();
    let port = treaties.find(|(_, t)| t.terms == TreatyTerms::TreatyPort(WIGAN));
    assert_eq!(port.map(|(_, t)| t.countries), Some([FRANCE, BRITAIN]));
}

#[test]
fn a_version_7_save_gains_rivals_that_make_up_their_own_minds() {
    let mut world = World::load(SAVE_V7).expect("version 7 saves stay readable");
    assert_eq!(world.defs().ai, AiDef::standard());
    let studies = |world: &World, country| world.state().countries.research[country].active;
    assert_eq!(studies(&world, FRANCE), [None; 3]);
    // Day 160 is 9 June. The rivals act on 1 July.
    run(&mut world, 22);
    assert_ne!(studies(&world, FRANCE), [None; 3]);
    // Nobody decides for the player.
    assert_eq!(studies(&world, BRITAIN), [None; 3]);
}
