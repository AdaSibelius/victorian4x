//! Companies on the small world: how they start and grow, what rules them, and what they carry.

mod carriers;
mod charters;
mod favors;
mod growth;
mod rule;

use defs::{
    BuildingId, BuildingTypeId, CompanyId, CountryId, Defs, LawId, NodeId, Posting, StartBuilding,
    StartPop,
};
use sim::World;

use crate::common::{run, BRITAIN};
use crate::conservation::money;
use crate::setup::*;

const FRANCE: CountryId = CountryId(1);
/// The first one after the carriers of both countries.
const MINERS: CompanyId = CompanyId(2);
// Positions in governance.ron.
const STOCK: LawId = LawId(12);
const REGULATED: LawId = LawId(13);
const HALF_STATE: LawId = LawId(14);

/// Laborers in London and at Wigan burn 5 coal per 1,000, and only Wigan has a mine. Clerks own
/// what there is, and one company for each industry is allowed. Iron costs nothing to build with, and
/// nobody but companies builds.
fn mining(change: impl FnOnce(&mut Defs)) -> World {
    world(|defs| {
        defs.companies.founding.rivals = 1;
        defs.professions[LABORERS].basic_needs = vec![amount(COAL, 5.0)];
        defs.professions[LABORERS].luxury_needs.clear();
        defs.scenario.buildings.truncate(1);
        staff_the_ironworks(defs);
        defs.scenario.pops.push(StartPop {
            node: LONDON,
            profession: LABORERS,
            size: 40_000,
            enslaved: false,
        });
        for building in defs.buildings.iter_mut() {
            building.construction_cost.clear();
        }
        change(defs);
    })
}

/// A mine in London of its own, next to that of Wigan.
fn another_mine(defs: &mut Defs) {
    defs.scenario.buildings.push(StartBuilding {
        node: LONDON,
        building: COAL_MINE,
        method: HAND_MINING,
        level: 1,
    });
}

/// Weeks until something is true at the end of one, with no money made or lost on the way.
fn until(world: &mut World, most: u32, reached: impl Fn(&World) -> bool) {
    step_until(world, most, 7, reached);
}

/// The same for what only the accounts of the running week show: companies decide on the first of a
/// month.
fn until_the_day(world: &mut World, most: u32, reached: impl Fn(&World) -> bool) {
    step_until(world, most, 1, reached);
}

fn step_until(world: &mut World, weeks: u32, days: u32, reached: impl Fn(&World) -> bool) {
    let before = money(world.state());
    for _ in 0..weeks * 7 / days {
        if reached(world) {
            return;
        }
        run(world, days);
        assert_close(money(world.state()), before);
    }
    panic!("not in {weeks} weeks");
}

fn is_founded(world: &World) -> bool {
    world.state().companies.home.len() > MINERS.0 as usize
}

fn sites(world: &World) -> Vec<BuildingId> {
    world.state().companies.sites_of(MINERS).collect()
}

fn places(world: &World) -> Vec<NodeId> {
    let node = |site| world.state().buildings.node[site];
    sites(world).into_iter().map(node).collect()
}

fn posted(world: &World, posting: Posting) -> f64 {
    world.explain_posting(BRITAIN, posting, None)
}
