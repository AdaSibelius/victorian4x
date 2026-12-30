//! Forces of the first day and refused offers in saves (issue #19, save version 14).

use std::sync::Arc;

use defs::{AiDef, ComponentId, NodeId, Pact, Part, Parts, StartForce, WorldCommand};
use sim::World;

use crate::campaign::FRANCE;
use crate::common::{run, BRITAIN};
use crate::warring::warring_defs;

/// `crisis_campaign()`, written when saves were at version 14. Never regenerate it.
const SAVE_V14: &[u8] = include_bytes!("../fixtures/save_v14.bin");
const SAVE_V13: &[u8] = include_bytes!("../fixtures/save_v13.bin");

/// 70 days in which France, which had an army from the start, leaves an alliance that Britain offers
/// without an answer.
pub fn crisis_campaign() -> World {
    let mut defs = (*warring_defs()).clone();
    let infantry = Part {
        component: ComponentId(5),
        count: 1,
    };
    defs.scenario.forces = vec![StartForce {
        node: NodeId(2),
        parts: Parts::new(&[infantry]).expect("it is one part"),
        count: 2,
    }];
    let mut world = World::new(Arc::new(defs), 42);
    let offer = WorldCommand::ProposePact {
        country: BRITAIN,
        partner: FRANCE,
        pact: Pact::Alliance,
    };
    assert_eq!(world.submit(offer), Ok(()));
    run(&mut world, 70);
    world
}

#[test]
fn a_version_14_save_loads_with_the_forces_of_the_first_day_and_what_was_refused() {
    let world = World::load(SAVE_V14).expect("version 14 saves stay readable");
    assert_eq!(world, crisis_campaign());
    let state = world.state();
    assert_eq!(state.forces.formations.country.iter().next(), Some(&FRANCE));
    let refused = &state.diplomacy.refused;
    assert!(refused.contains_key(&(BRITAIN, FRANCE, Pact::Alliance)));
}

#[test]
fn a_version_13_save_goes_on_without_forces_it_never_had_and_by_the_built_in_rules() {
    let world = World::load(SAVE_V13).expect("version 13 saves stay readable");
    assert!(world.defs().scenario.forces.is_empty());
    assert!(world.state().forces.formations.node.is_empty());
    assert!(world.state().diplomacy.refused.is_empty());
    let standard = AiDef::standard().statecraft.repeat_offer_at;
    assert_eq!(world.defs().ai.statecraft.repeat_offer_at, standard);
}
