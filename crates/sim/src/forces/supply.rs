//! What fleets and armies use up every day, what they stock up on at the market where they are,
//! and what lacking it does to them.

use defs::{Cause, Defs, DesignStat, FormationId, GoodId, Mission, NodeId, Term};

use super::design::explain_design;
use crate::diplomacy::admits;
use crate::economy::materials;
use crate::explain::Sum;
use crate::state::{Goods, State, SupplyDay};

/// Units of a good that a formation uses up in a week, the way it lives today.
pub(crate) fn explain_upkeep(
    state: &State,
    defs: &Defs,
    formation: FormationId,
    good: GoodId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let formations = &state.forces.formations;
    let parts = &state.forces.designs.parts[formations.design[formation]];
    let (ships, armies) = (&defs.military.ships, &defs.military.armies);
    let mut sum = Sum::new(out);
    if ships.fuel == Some(good) {
        let mut burn = Vec::new();
        explain_design(defs, parts, DesignStat::CoalBurn, Some(&mut burn));
        for term in burn {
            let weekly = term.amount * 7.0 / defs.goods[good].tons_per_unit;
            sum.add(term.cause, weekly);
        }
        if formations.voyage[formation].is_none() && sum.total() > 0.0 {
            match formations.mission[formation] {
                Some(Mission::SeaLane(_)) => {
                    sum.scale(Cause::OnPatrol, defs.diplomacy.seas.fuel_on_patrol);
                }
                _ => sum.scale(Cause::AtAnchor, ships.fuel_at_anchor),
            }
        }
    }
    for (supplies, cause, stat) in [
        (
            &ships.supplies,
            Cause::Displacement,
            DesignStat::Displacement,
        ),
        (&armies.supplies, Cause::Soldiers, DesignStat::Soldiers),
    ] {
        let size = explain_design(defs, parts, stat, None);
        let item = supplies.iter().find(|item| item.good == good);
        if let Some(item) = item.filter(|_| size > 0.0) {
            sum.add(cause, item.amount * size / 1000.0);
        }
    }
    if sum.total() > 0.0 {
        sum.scale(Cause::Units, f64::from(formations.count[formation]));
        if formations.strength[formation] < 1.0 {
            sum.scale(Cause::Strength, formations.strength[formation]);
        }
    }
    sum.total()
}

/// Units of every good that a formation carries when it lacks nothing: full bunkers, and some
/// weeks of everything else.
pub(crate) fn full_stores(state: &State, defs: &Defs, formation: FormationId) -> Goods {
    let formations = &state.forces.formations;
    let parts = &state.forces.designs.parts[formations.design[formation]];
    let count = f64::from(formations.count[formation]) * formations.strength[formation];
    let bunkers = explain_design(defs, parts, DesignStat::Bunkers, None) * count;
    let stores = |good| {
        if defs.military.ships.fuel == Some(good) && bunkers > 0.0 {
            return bunkers / defs.goods[good].tons_per_unit;
        }
        let weekly = explain_upkeep(state, defs, formation, good, None);
        weekly * defs.military.supply.stores_weeks
    };
    defs.goods.ids().map(stores).collect()
}

/// Formations that can buy supplies at a node: those that lie there and are welcome.
pub(crate) fn supplied_at(state: &State, node: NodeId) -> impl Iterator<Item = FormationId> + '_ {
    let formations = &state.forces.formations;
    formations.node.ids().filter(move |formation| {
        formations.node[*formation] == node
            && formations.voyage[*formation].is_none()
            && admits(state, node, formations.country[*formation])
    })
}

pub(crate) fn missing_stores(
    state: &State,
    defs: &Defs,
    formation: FormationId,
) -> Vec<(GoodId, f64)> {
    let full = full_stores(state, defs, formation);
    materials::missing(&full, &state.forces.formations.stores[formation])
}

/// Use up a day of supplies, and grow more or less ready with what there was of them.
pub(super) fn consume(state: &mut State, defs: &Defs) {
    for formation in state.forces.formations.node.ids() {
        let daily = |good| explain_upkeep(state, defs, formation, good, None) / 7.0;
        let needed: Goods = defs.goods.ids().map(daily).collect();
        let formations = &mut state.forces.formations;
        let stores = &mut formations.stores[formation];
        let mut used = needed.clone();
        for good in needed.ids() {
            used[good] = needed[good].min(stores[good]);
            stores[good] -= used[good];
        }
        let day = SupplyDay {
            before: formations.readiness[formation],
            needed,
            used,
        };
        formations.readiness[formation] = readiness_after(defs, &day, None);
        formations.last_day[formation] = Some(day);
    }
}

/// `readiness += speed * (supply - readiness)`, where supply is the share of the needed goods
/// that there was, each counted by its cost at base prices.
fn readiness_after(defs: &Defs, day: &SupplyDay, out: Option<&mut Vec<Term>>) -> f64 {
    let speed = defs.military.supply.readiness_speed;
    let mut supply = Vec::new();
    materials::explain_delivered(defs, &day.needed, &day.used, Some(&mut supply));
    let mut sum = Sum::new(out);
    sum.add(Cause::CarriedOver, (1.0 - speed) * day.before);
    for term in &supply {
        sum.add(term.cause, speed * term.amount);
    }
    if supply.is_empty() {
        // Who needs nothing lacks nothing.
        sum.add(Cause::Whole, speed);
    }
    sum.total()
}

/// From 0 to 1.
pub(crate) fn explain_readiness(
    state: &State,
    defs: &Defs,
    formation: FormationId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let formations = &state.forces.formations;
    match &formations.last_day[formation] {
        Some(day) => readiness_after(defs, day, out),
        None => crate::explain::as_set(formations.readiness[formation], out),
    }
}

/// Share of its stores of a good that a formation has filled. 1 for a good it does not use.
pub(crate) fn explain_stores(
    state: &State,
    defs: &Defs,
    formation: FormationId,
    good: GoodId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let full = full_stores(state, defs, formation)[good];
    let mut sum = Sum::new(out);
    sum.add(Cause::Whole, 1.0);
    if full > 0.0 {
        // A voyage takes more supplies than a rest in port, so stores can be more than full.
        let share = state.forces.formations.stores[formation][good] / full;
        sum.add(Cause::Good(good), share.min(1.0) - 1.0);
    }
    sum.total()
}
