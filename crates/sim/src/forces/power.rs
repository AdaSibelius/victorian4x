//! What fleets and armies can do in battle, and what battles cost them.

use defs::{Arm, Cause, CountryId, Defs, DesignStat, FormationId, IdVec, Parts, Term};

use super::arm_of;
use super::design::explain_design;
use crate::economy::materials;
use crate::explain::Sum;
use crate::state::State;

/// Fighting power: guns and men, and how fit and well supplied they are.
pub(crate) fn explain_power(
    state: &State,
    defs: &Defs,
    formation: FormationId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let formations = &state.forces.formations;
    let parts = &state.forces.designs.parts[formations.design[formation]];
    let stat = |stat| explain_design(defs, parts, stat, None);
    let count = f64::from(formations.count[formation]);
    let mut sum = Sum::new(out);
    match arm_of(state, defs, formation) {
        Arm::Armies => {
            let thousands = stat(DesignStat::Soldiers) / 1000.0;
            if thousands <= 0.0 {
                return 0.0;
            }
            sum.add(Cause::Soldiers, count * thousands);
            sum.scale(Cause::Firepower, stat(DesignStat::Firepower) / thousands);
        }
        Arm::Ships => {
            sum.add(Cause::Units, count);
            scale_by_ship(&mut sum, defs, parts);
        }
    }
    sum.scale(Cause::Strength, formations.strength[formation]);
    sum.scale(Cause::Readiness, formations.readiness[formation]);
    let without = defs.diplomacy.fronts.power_without_supplies;
    let supplied = supplied(state, defs, formation);
    sum.scale(Cause::SuppliesAtHand, without + (1.0 - without) * supplied);
    sum.total()
}

/// From a number of ships to their power, when nothing is missing on them.
fn scale_by_ship(sum: &mut Sum<'_>, defs: &Defs, parts: &Parts) {
    let stat = |stat| explain_design(defs, parts, stat, None);
    sum.scale(Cause::Firepower, stat(DesignStat::Firepower));
    let armor = defs.diplomacy.seas.armor_weight * stat(DesignStat::Armor);
    sum.scale(Cause::Armor, 1.0 + armor);
}

/// Power of one ship of a class, when nothing is missing on it.
pub(crate) fn ship_power(defs: &Defs, parts: &Parts) -> f64 {
    let mut sum = Sum::new(None);
    sum.add(Cause::Units, 1.0);
    scale_by_ship(&mut sum, defs, parts);
    sum.total()
}

/// Share of what it needed on its last day that a formation had. New ones have nothing yet.
fn supplied(state: &State, defs: &Defs, formation: FormationId) -> f64 {
    match &state.forces.formations.last_day[formation] {
        None => 0.0,
        Some(day) if day.needed.iter().all(|amount| *amount <= 0.0) => 1.0,
        Some(day) => materials::explain_delivered(defs, &day.needed, &day.used, None),
    }
}

/// Men in the armies of every country, without those lost.
pub(crate) fn soldiers(state: &State, defs: &Defs) -> IdVec<CountryId, f64> {
    let forces = &state.forces;
    let mut men: IdVec<CountryId, f64> = state.countries.treasury.iter().map(|_| 0.0).collect();
    for id in forces.formations.country.ids() {
        let parts = &forces.designs.parts[forces.formations.design[id]];
        let each = explain_design(defs, parts, DesignStat::Soldiers, None);
        let count = f64::from(forces.formations.count[id]) * forces.formations.strength[id];
        men[forces.formations.country[id]] += each * count;
    }
    men
}

/// Of all fleets and armies of a country.
pub(crate) fn explain_national_power(
    state: &State,
    defs: &Defs,
    country: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let formations = &state.forces.formations;
    let mut sum = Sum::new(out);
    let ours = formations.country.ids();
    for id in ours.filter(|id| formations.country[*id] == country) {
        sum.add(Cause::Formation(id), explain_power(state, defs, id, None));
    }
    sum.total()
}

pub(crate) fn national_power(state: &State, defs: &Defs, country: CountryId) -> f64 {
    explain_national_power(state, defs, country, None)
}

/// `share` of the strength it has is lost. Too weak a formation gives up its mission.
pub(crate) fn lose_strength(state: &mut State, defs: &Defs, formation: FormationId, share: f64) {
    let formations = &mut state.forces.formations;
    let strength = &mut formations.strength[formation];
    *strength *= 1.0 - share;
    if *strength < defs.diplomacy.fronts.withdraws_at {
        formations.mission[formation] = None;
    }
}
