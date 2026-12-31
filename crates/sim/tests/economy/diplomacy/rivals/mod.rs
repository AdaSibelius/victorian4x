//! What countries do that nobody plays. Unless a test says otherwise, Britain is the player's.

mod arms;
mod colonies;
mod crises;
mod gate;
mod industry;
mod players;
mod statecraft;
mod war;

use defs::Interrupt;

use super::*;

const RIVALS: [CountryId; 2] = [FRANCE, PRUSSIA];

/// The real scenario with its rivals awake.
fn scenario(seed: u64, change: impl FnOnce(&mut Defs)) -> World {
    let mut defs = scenario_defs();
    defs.ai.enabled = true;
    change(&mut defs);
    World::new(defs.into(), seed)
}

/// The small world of [`theater`] with its rivals awake. They have no money to spend.
fn awake(change: impl FnOnce(&mut Defs)) -> World {
    theater(|defs| {
        defs.ai.enabled = true;
        defs.ai.industry.reserve_weeks = 1e9;
        change(defs);
    })
}

fn happened(world: &World, wanted: impl Fn(Interrupt) -> bool) -> bool {
    world
        .state()
        .log
        .iter()
        .any(|entry| wanted(entry.interrupt))
}

/// Run until something happens that `wanted` picks, for at most `days`.
fn await_event(world: &mut World, days: u32, wanted: impl Fn(Interrupt) -> bool) -> Interrupt {
    let mut seen = world.state().log.len();
    for _ in 0..days {
        run(world, 1);
        let new = &world.state().log[seen..];
        if let Some(entry) = new.iter().find(|entry| wanted(entry.interrupt)) {
            return entry.interrupt;
        }
        seen = world.state().log.len();
    }
    panic!(
        "nothing of the kind in {days} days: {:?}",
        world.state().log
    );
}

fn levels(world: &World, country: CountryId) -> u32 {
    levels_where(world, |node| {
        world.state().nodes.owner[node] == Some(country)
    })
}

fn levels_where(world: &World, wanted: impl Fn(NodeId) -> bool) -> u32 {
    let state = world.state();
    let there = |id: &BuildingId| wanted(state.buildings.node[*id]);
    let buildings = state.buildings.node.ids().filter(there);
    buildings.map(|id| state.buildings.level[id]).sum()
}
