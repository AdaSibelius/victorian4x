//! Forces of the first day, refused offers, blocs, partitions, and conferences in saves (issue #19, save version 14).

use std::sync::Arc;

use defs::{
    AiDef, Bargain, ComponentId, Control, CountryId, Demand, Demands, LinkDef, LinkModeId, NodeDef,
    NodeId, Pact, Part, Parts, StartForce, WarId, WorldCommand,
};
use sim::World;

use crate::campaign::FRANCE;
use crate::common::{run, BRITAIN};
use crate::warring::warring_defs;

/// `crisis_campaign()`, written when saves were at version 14. Never regenerate it.
const SAVE_V14: &[u8] = include_bytes!("../fixtures/save_v14.bin");
const SAVE_V13: &[u8] = include_bytes!("../fixtures/save_v13.bin");

const PRUSSIA: CountryId = CountryId(2);
const WIGAN: NodeId = NodeId(1);
const PARIS: NodeId = NodeId(2);
const CAPE: NodeId = NodeId(3);

/// 70 days in which France, which had an army from the start, leaves an alliance that Britain offers
/// without an answer. Then France and Prussia divide the Delta, Britain protects Prussia, and stands
/// by it when France makes demands. The leaders sign a deal that Britain has not agreed to yet.
pub fn crisis_campaign() -> World {
    let mut defs = (*warring_defs()).clone();
    let infantry = Part {
        component: ComponentId(5),
        count: 1,
    };
    defs.scenario.forces = vec![StartForce {
        node: PARIS,
        parts: Parts::new(&[infantry]).expect("it is one part"),
        count: 2,
    }];
    let delta = defs.scenario.nodes.push(NodeDef {
        key: "delta".into(),
        name: "Delta".into(),
        position: (4.0, 20.0),
        control: Control::Frontier,
        ..defs.scenario.nodes[CAPE].clone()
    });
    for from in [PARIS, CAPE] {
        defs.scenario.links.push(LinkDef {
            from,
            to: delta,
            mode: LinkModeId(0),
            distance_km: 900.0,
            level: 1,
        });
    }
    // Prussia is none of them.
    defs.diplomacy.crises.great_powers = 2;
    // A built-in number of that time.
    defs.diplomacy.pacts.trade.relations = 10.0;
    // Every store was empty on the first day, as without a reserve today (ADR-091).
    defs.economy.freight.stock_weeks = 1.0;
    let mut world = World::new(Arc::new(defs), 42);
    let propose = |country, partner, pact| WorldCommand::ProposePact {
        country,
        partner,
        pact,
    };
    order(&mut world, propose(BRITAIN, FRANCE, Pact::Alliance));
    run(&mut world, 69);
    for (country, pact) in [(FRANCE, Pact::Partition), (BRITAIN, Pact::Protection)] {
        order(&mut world, propose(country, PRUSSIA, pact));
        let treaty = world.state().diplomacy.treaties.ids().last();
        let answer = WorldCommand::AnswerPact {
            country: PRUSSIA,
            treaty: treaty.expect("it was just proposed"),
            accept: true,
        };
        order(&mut world, answer);
    }
    let war = WarId(0);
    let one = |demand| Demands::new(&[demand]).expect("it is one");
    let port = Demand::TreatyPort(WIGAN);
    for command in [
        WorldCommand::StartPlay {
            country: FRANCE,
            target: PRUSSIA,
            demands: one(Demand::Reparations),
        },
        WorldCommand::JoinSide {
            country: BRITAIN,
            war,
            with: PRUSSIA,
            demand: Some(Demand::Reparations),
        },
        WorldCommand::AddDemand {
            country: FRANCE,
            war,
            demand: port,
        },
        WorldCommand::CallConference {
            country: PRUSSIA,
            war,
        },
        WorldCommand::OfferDeal {
            country: FRANCE,
            war,
            bargain: Bargain {
                asks: one(port),
                grants: one(Demand::Reparations),
            },
        },
        WorldCommand::AcceptDeal {
            country: PRUSSIA,
            war,
        },
    ] {
        order(&mut world, command);
    }
    world
}

fn order(world: &mut World, command: WorldCommand) {
    assert_eq!(world.submit(command), Ok(()), "{command:?}");
    run(world, 1);
}

#[test]
fn a_version_14_save_loads_in_the_middle_of_a_crisis() {
    let world = World::load(SAVE_V14).expect("version 14 saves stay readable");
    let rerun = crisis_campaign();
    let mut defs = (**rerun.defs()).clone();
    defs.economy.freight.stock_weeks = world.defs().economy.freight.stock_weeks;
    assert_eq!(**world.defs(), defs);
    let state = world.state();
    // Prices count less of what is in store since ADR-088, and so does the money that changed hands.
    let mut expected = rerun.state().clone();
    expected.nodes.market = state.nodes.market.clone();
    expected.buildings.cash = state.buildings.cash.clone();
    let (now, then) = (&mut expected.countries, &state.countries);
    now.treasury = then.treasury.clone();
    now.ledger = then.ledger.clone();
    now.averages = then.averages.clone();
    now.bank = then.bank.clone();
    now.standing = then.standing.clone();
    assert_eq!(*state, expected);
    assert_eq!(state.forces.formations.country.iter().next(), Some(&FRANCE));
    let diplomacy = &state.diplomacy;
    let offer = (BRITAIN, FRANCE, Pact::Alliance);
    assert!(diplomacy.refused.contains_key(&offer));
    assert_eq!(diplomacy.partitions.len(), 1);
    let conflict = &diplomacy.wars[WarId(0)];
    assert_eq!(conflict.sides[0].claims.len(), 2);
    assert_eq!(conflict.sides[1].members, [PRUSSIA, BRITAIN]);
    let deal = conflict.deal.as_ref().expect("the leaders have signed");
    assert!(deal.waiting.contains(&BRITAIN));
}

#[test]
fn a_version_13_save_goes_on_without_forces_it_never_had_and_by_the_built_in_rules() {
    let world = World::load(SAVE_V13).expect("version 13 saves stay readable");
    assert!(world.defs().scenario.forces.is_empty());
    assert!(world.state().forces.formations.node.is_empty());
    let diplomacy = &world.state().diplomacy;
    assert!(diplomacy.refused.is_empty() && diplomacy.partitions.is_empty());
    let standard = AiDef::standard().statecraft.repeat_offer_at;
    assert_eq!(world.defs().ai.statecraft.repeat_offer_at, standard);
}
