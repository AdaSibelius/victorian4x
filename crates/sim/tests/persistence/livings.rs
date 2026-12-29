//! Livings besides jobs and projects of owners in saves, and what saves from before them gain.

use std::sync::Arc;

use defs::{AiDef, BuildingTypeId, LivelihoodDef, MethodId, NodeId, PopId, ProfessionId, StartPop};
use sim::World;

use crate::campaign::FRANCE;
use crate::common::{fixture_defs, run, BRITAIN};

/// `living_campaign()`, written when saves were at version 9. Never regenerate it.
const SAVE_V9: &[u8] = include_bytes!("../fixtures/save_v9.bin");
const SAVE_V8: &[u8] = include_bytes!("../fixtures/save_v8.bin");

const WIGAN: NodeId = NodeId(1);
const WIGAN_LABORERS: PopId = PopId(1);
const LONDON_LABORERS: PopId = PopId(4);

/// 100 days in which somebody plays France, and owners build a mine in London, where laborers want
/// coal. Everyone lives by the built-in rules, and a fifth of the workers of Wigan have a plot.
pub fn living_campaign() -> World {
    let mut defs = (*fixture_defs()).clone();
    defs.livelihoods = LivelihoodDef::standard(&defs.professions);
    defs.scenario.player = Some(FRANCE);
    defs.scenario.nodes[WIGAN].plots = 1000;
    defs.scenario.pops.push(StartPop {
        node: NodeId(0),
        profession: ProfessionId(0),
        size: 20_000,
        enslaved: false,
    });
    // Nobody makes the iron that a mine takes.
    defs.buildings[BuildingTypeId(0)].construction_cost.clear();
    // Nobody sells grain. Were it to get dearer, nobody would have money to spare for servants.
    defs.economy.market.price_swing = 0.0;
    let mut world = World::new(Arc::new(defs), 42);
    run(&mut world, 100);
    world
}

#[test]
fn a_version_9_save_loads_with_its_livings_its_owners_and_who_plays() {
    let mut world = World::load(SAVE_V9).expect("version 9 saves stay readable");
    assert_eq!(world.defs().scenario.player, Some(FRANCE));
    assert_eq!(world.defs().scenario.nodes[WIGAN].plots, 1000);
    let state = world.state();
    assert_eq!((state.days_elapsed, state.seed), (100, 42));
    let livings = &state.pops.livings;
    assert!(livings[WIGAN_LABORERS].land > 0.0);
    assert!(livings[WIGAN_LABORERS].army > 0.0);
    let served = |pop: PopId| livings[pop].service;
    assert!(served(WIGAN_LABORERS) + served(LONDON_LABORERS) > 0.0);
    // The first project of the owners, who paid for it from their savings.
    let (site, project) = private_project(&world).expect("they are at work");
    assert_eq!(site, NodeId(0));
    let mine = defs::Work::Building {
        building_type: BuildingTypeId(0),
        method: MethodId(0),
    };
    assert_eq!(project, mine);
    let levels = |world: &World| world.state().buildings.level.iter().sum::<u32>();
    let before = levels(&world);
    run(&mut world, 200);
    assert!(levels(&world) > before);
}

fn private_project(world: &World) -> Option<(NodeId, defs::Work)> {
    let projects = &world.state().nodes.projects;
    let mut nodes = projects.ids();
    nodes.find_map(|node| {
        let private = projects[node].iter().find(|p| p.purse.is_some());
        private.map(|project| (node, project.work))
    })
}

#[test]
fn a_version_8_save_gains_livings_plots_and_a_tax_rule_and_britain_stays_the_players() {
    let mut world = World::load(SAVE_V8).expect("version 8 saves stay readable");
    let defs = Arc::clone(world.defs());
    assert_eq!(defs.scenario.player, Some(BRITAIN));
    assert_eq!(defs.livelihoods, LivelihoodDef::standard(&defs.professions));
    assert_eq!(defs.ai.budget, AiDef::standard().budget);
    // Half of the fifth of 26,000 people at Wigan who work.
    assert_eq!(defs.scenario.nodes[WIGAN].plots, 2600);
    let without = |world: &World| world.explain_unemployment(WIGAN_LABORERS, None);
    let before = without(&world);
    assert_eq!(world.state().pops.livings[WIGAN_LABORERS].land, 0.0);
    // A week, after which everyone has looked for a living.
    run(&mut world, 7);
    assert!(world.state().pops.livings[WIGAN_LABORERS].land > 0.0);
    assert!(without(&world) < before);
}
