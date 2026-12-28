//! Shipyards and arsenals: each builds its first order from delivered goods.

use defs::{Arm, BuildingId, Cause, Defs, DesignId, DesignStat, GoodId, ProjectId, Term, Yard};

use super::design::explain_design;
use crate::economy::{self, materials};
use crate::explain::Sum;
use crate::state::{no_goods, Goods, State, UnitOrder};

/// Counts as finished despite rounding.
const FINISHED: f64 = 1.0 - 1e-9;

/// What a building can build, if it is a shipyard or arsenal.
fn yard_at<'a>(state: &State, defs: &'a Defs, building: BuildingId) -> Option<&'a Yard> {
    let building_type = *state.buildings.building_type.get(building)?;
    let mut yards = defs.military.yards.iter();
    yards.find(|yard| yard.building == building_type)
}

pub(crate) fn order(
    state: &mut State,
    defs: &Defs,
    building: BuildingId,
    design: DesignId,
    count: u16,
) {
    let id = ProjectId(state.nodes.projects_queued);
    state.nodes.projects_queued += 1;
    let queue = state.forces.yards.entry(building).or_default();
    queue.push(UnitOrder {
        id,
        design,
        count,
        delivered: no_goods(defs),
        work: 0.0,
    });
}

/// The goods at the yard are lost, like those of any other project.
pub(crate) fn cancel(state: &mut State, order: ProjectId) {
    if let Some((yard, at)) = state.find_unit_order(order) {
        state.forces.yards.entry(yard).or_default().remove(at);
    }
}

/// `place` counts from 0; one past the end is the end.
pub(crate) fn reorder(state: &mut State, order: ProjectId, place: u32) {
    if let Some((yard, at)) = state.find_unit_order(order) {
        let queue = state.forces.yards.entry(yard).or_default();
        let moved = queue.remove(at);
        queue.insert((place as usize).min(queue.len()), moved);
    }
}

/// Everything that goes into an order.
fn needed(state: &State, defs: &Defs, order: &UnitOrder) -> Goods {
    let parts = &state.forces.designs.parts[order.design];
    let each = |good| explain_design(defs, parts, DesignStat::Cost(good), None);
    let goods = defs.goods.ids();
    goods
        .map(|good| each(good) * f64::from(order.count))
        .collect()
}

/// Tons of ships or numbers of soldiers in an order.
fn total_work(state: &State, defs: &Defs, order: &UnitOrder) -> f64 {
    let parts = &state.forces.designs.parts[order.design];
    let sizes = [DesignStat::Displacement, DesignStat::Soldiers];
    let size = sizes.map(|stat| explain_design(defs, parts, stat, None));
    size.iter().sum::<f64>() * f64::from(order.count)
}

/// The order a yard is working on. It works only for the country that owns it.
fn current(state: &State, yard: BuildingId) -> Option<&UnitOrder> {
    let order = state.forces.yards.get(&yard)?.first()?;
    let client = state.forces.designs.country[order.design];
    let owner = state.governor(state.buildings.node[yard]);
    (owner == Some(client)).then_some(order)
}

/// What the state still has to buy for the first order of a yard.
pub(crate) fn missing_materials(
    state: &State,
    defs: &Defs,
    yard: BuildingId,
) -> Vec<(GoodId, f64)> {
    current(state, yard).map_or_else(Vec::new, |order| {
        materials::missing(&needed(state, defs, order), &order.delivered)
    })
}

/// Tons of ships built, or soldiers equipped, in a day. A yard that sells nothing does what its
/// staff and inputs of last week allow. One with a product of its own lays people off when that
/// does not sell, and has them to spare for orders, so only its size and equipment count. 0 for
/// buildings that are no yard.
pub(crate) fn explain_work(
    state: &State,
    defs: &Defs,
    building: BuildingId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let yard = yard_at(state, defs, building);
    let run = state.buildings.last_run[building].as_ref();
    let (Some(yard), Some(run)) = (yard, run) else {
        return 0.0;
    };
    let mut sum = Sum::new(out);
    sum.add(
        Cause::BaseOutput,
        f64::from(run.level) * yard.work_per_level,
    );
    if defs.methods[run.method].outputs.is_empty() {
        economy::scale_by_run(&mut sum, defs, run);
    } else {
        let throughput = economy::throughput(defs, run.level);
        sum.scale(Cause::Throughput, throughput);
        sum.scale(Cause::EquipmentCondition, run.equipment_factor);
    }
    sum.total()
}

/// One day of work on the first order of every yard. Work uses up its part of every good, so it
/// stands still until enough of all of them has arrived.
pub(super) fn work(state: &mut State, defs: &Defs) {
    let yards: Vec<BuildingId> = state.forces.yards.keys().copied().collect();
    for yard in yards {
        let Some(order) = current(state, yard) else {
            continue;
        };
        let total = total_work(state, defs, order);
        let supplied = materials::supplied(&needed(state, defs, order), &order.delivered);
        let done = order.work + explain_work(state, defs, yard, None);
        let done = done.min(supplied * total).max(order.work);
        let queue = state.forces.yards.entry(yard).or_default();
        if done < total * FINISHED {
            queue[0].work = done;
        } else {
            let order = queue.remove(0);
            commission(state, defs, yard, &order);
        }
    }
}

/// The finished units form a fleet or army where they were built. It has to stock up first.
fn commission(state: &mut State, defs: &Defs, yard: BuildingId, order: &UnitOrder) {
    let formations = &mut state.forces.formations;
    let country = state.forces.designs.country[order.design];
    formations.country.push(country);
    formations.design.push(order.design);
    formations.count.push(order.count);
    formations.node.push(state.buildings.node[yard]);
    formations.voyage.push(None);
    formations.stores.push(no_goods(defs));
    formations.strength.push(1.0);
    formations.refit.push(no_goods(defs));
    formations.mission.push(None);
    let readiness = defs.military.supply.starting_readiness;
    formations.readiness.push(readiness);
    formations.last_day.push(None);
}

/// Share of the work on an order that is done.
pub(crate) fn explain_progress(
    state: &State,
    defs: &Defs,
    order: &UnitOrder,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut sum = Sum::new(out);
    sum.add(Cause::Whole, 1.0);
    let done = order.work / total_work(state, defs, order);
    sum.add(Cause::DaysLeft, done - 1.0);
    sum.total()
}

pub(crate) fn explain_materials(
    state: &State,
    defs: &Defs,
    order: &UnitOrder,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    materials::explain_delivered(defs, &needed(state, defs, order), &order.delivered, out)
}

/// Whether a yard builds this arm. Ships need water to be launched into.
pub(crate) fn can_build(
    state: &State,
    defs: &Defs,
    building: BuildingId,
    arm: Arm,
) -> Result<(), crate::CommandRejection> {
    let yard = yard_at(state, defs, building).ok_or(crate::CommandRejection::NotAYard)?;
    if yard.builds != arm {
        return Err(crate::CommandRejection::OtherYard);
    }
    if arm == Arm::Ships && !economy::is_port(defs, state, state.buildings.node[building]) {
        return Err(crate::CommandRejection::NoPort);
    }
    Ok(())
}
