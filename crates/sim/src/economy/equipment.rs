//! Installed equipment, its wear, and method switches.

use defs::{BuildingId, Cause, Defs, GoodId, MethodId, Term};

use crate::explain::Sum;
use crate::state::State;

/// Counts as complete despite rounding in deliveries.
const COMPLETE: f64 = 1.0 - 1e-9;

/// Share of the equipment the building's method needs that is installed: the scarcest good
/// decides.
pub(crate) fn explain_condition(
    state: &State,
    defs: &Defs,
    building: BuildingId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let installed = &state.buildings.equipment[building];
    let scarcest = required(state, defs, building, state.buildings.method[building])
        .map(|(good, amount)| (good, installed[good] / amount))
        .filter(|(_, share)| *share < 1.0)
        .min_by(|(_, a), (_, b)| a.total_cmp(b));
    let mut sum = Sum::new(out);
    sum.add(Cause::Whole, 1.0);
    if let Some((good, share)) = scarcest {
        sum.add(Cause::Good(good), share - 1.0);
    }
    sum.total()
}

/// Equipment for `method` at the building's current level.
fn required<'a>(
    state: &State,
    defs: &'a Defs,
    building: BuildingId,
    method: MethodId,
) -> impl Iterator<Item = (GoodId, f64)> + 'a {
    let levels = f64::from(state.buildings.level[building]);
    defs.methods[method]
        .equipment
        .iter()
        .map(move |item| (item.good, item.amount * levels))
}

/// Replacements for worn equipment.
pub(super) fn missing_spares(
    state: &State,
    defs: &Defs,
    building: BuildingId,
) -> Vec<(GoodId, f64)> {
    let installed = &state.buildings.equipment[building];
    required(state, defs, building, state.buildings.method[building])
        .map(|(good, amount)| (good, amount - installed[good]))
        .filter(|(_, amount)| *amount > 0.0)
        .collect()
}

/// Equipment still to be bought before the building can switch to its pending method.
pub(super) fn missing_upgrade(
    state: &State,
    defs: &Defs,
    building: BuildingId,
) -> Vec<(GoodId, f64)> {
    let Some(pending) = state.buildings.pending[building] else {
        return Vec::new();
    };
    let buffered = &state.buildings.buffer[building];
    required(state, defs, building, pending)
        .map(|(good, amount)| (good, amount - buffered[good]))
        .filter(|(_, amount)| *amount > 0.0)
        .collect()
}

/// Switch methods where the buffer is complete, scrapping the old equipment. Without a
/// pending switch, the buffer holds leftovers that serve as spares.
pub(super) fn install(state: &mut State, defs: &Defs) {
    for building in state.buildings.node.ids() {
        if let Some(pending) = state.buildings.pending[building] {
            let buffered = &state.buildings.buffer[building];
            let complete = required(state, defs, building, pending)
                .all(|(good, amount)| buffered[good] >= amount * COMPLETE);
            if !complete {
                continue;
            }
            state.buildings.method[building] = pending;
            state.buildings.pending[building] = None;
            state.buildings.equipment[building].fill(0.0);
        }
        for (good, amount) in missing_spares(state, defs, building) {
            let buffered = &mut state.buildings.buffer[building][good];
            let moved = amount.min(*buffered);
            *buffered -= moved;
            state.buildings.equipment[building][good] += moved;
        }
    }
}

/// ADR-006: equipment in use wears, buffered equipment does not.
pub(super) fn wear(state: &mut State, defs: &Defs) {
    let kept = 1.0 - defs.economy.industry.wear_per_month;
    for amount in state
        .buildings
        .equipment
        .iter_mut()
        .flat_map(|e| e.iter_mut())
    {
        *amount *= kept;
    }
}
