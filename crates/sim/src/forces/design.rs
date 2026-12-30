//! What a design can do and what it costs, from its parts alone.

use defs::{Cause, ComponentDef, ComponentKind, Defs, DesignStat, Parts, Term};

use crate::explain::Sum;

const KM_PER_NAUTICAL_MILE: f64 = 1.852;

/// A number of a design, saved or not. The components must come from `defs`. What makes no sense
/// for a design, like the speed of an army, is 0.
pub fn explain_design(
    defs: &Defs,
    parts: &Parts,
    stat: DesignStat,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    match stat {
        DesignStat::Speed => explain_speed(defs, parts, out),
        DesignStat::Range => {
            let full = explain_design(defs, parts, DesignStat::Bunkers, None);
            explain_range(defs, parts, full, out)
        }
        _ => {
            let mut sum = Sum::new(out);
            for part in parts.iter() {
                let each = contribution(defs, &defs.components[part.component], stat);
                if each > 0.0 {
                    let amount = each * f64::from(part.count);
                    sum.add(Cause::Component(part.component), amount);
                }
            }
            sum.total()
        }
    }
}

/// What one component adds to a number that is a plain sum over all of them.
fn contribution(defs: &Defs, def: &ComponentDef, stat: DesignStat) -> f64 {
    match (stat, def.kind) {
        (DesignStat::Load, kind) => kind.load(),
        (DesignStat::Displacement, ComponentKind::Hull { capacity }) => {
            capacity * defs.military.ships.hull_weight
        }
        (DesignStat::Displacement, kind) => kind.load(),
        (
            DesignStat::CoalBurn,
            ComponentKind::Engine {
                coal_tons_per_day, ..
            },
        ) => coal_tons_per_day,
        (DesignStat::Bunkers, ComponentKind::Bunker { coal_tons, .. }) => coal_tons,
        (DesignStat::Armor, ComponentKind::Armor { rating, .. }) => rating,
        (
            DesignStat::Firepower,
            ComponentKind::Gun { firepower, .. }
            | ComponentKind::Infantry { firepower, .. }
            | ComponentKind::Artillery { firepower, .. },
        ) => firepower,
        (
            DesignStat::Soldiers,
            ComponentKind::Infantry { soldiers, .. } | ComponentKind::Artillery { soldiers, .. },
        ) => f64::from(soldiers),
        (DesignStat::Cost(good), _) => {
            let cost = def.cost.iter().filter(|item| item.good == good);
            cost.map(|item| item.amount).sum()
        }
        _ => 0.0,
    }
}

/// The Admiralty formula solved for speed, `(coefficient * horsepower)^(1/3)`, which is what the
/// engines would give a ship of one ton, times `displacement^(-2/9)`.
fn explain_speed(defs: &Defs, parts: &Parts, out: Option<&mut Vec<Term>>) -> f64 {
    let kinds = parts.iter().map(|part| {
        let def = &defs.components[part.component];
        (def.kind, f64::from(part.count))
    });
    let horsepower: f64 = kinds
        .map(|(kind, count)| match kind {
            ComponentKind::Engine { horsepower, .. } => horsepower * count,
            _ => 0.0,
        })
        .sum();
    let displacement = explain_design(defs, parts, DesignStat::Displacement, None);
    if horsepower <= 0.0 || displacement <= 0.0 {
        return 0.0;
    }
    let coefficient = defs.military.ships.admiralty_coefficient;
    let mut sum = Sum::new(out);
    sum.add(Cause::EnginePower, (coefficient * horsepower).cbrt());
    sum.scale(Cause::Displacement, displacement.powf(-2.0 / 9.0));
    sum.total()
}

/// Kilometers a day at full speed.
pub(super) fn km_per_day(defs: &Defs, parts: &Parts) -> f64 {
    explain_speed(defs, parts, None) * KM_PER_NAUTICAL_MILE * 24.0
}

/// Kilometers a ship can sail with `coal` tons on board: provisions last for `endurance_days`,
/// and coal may run out sooner.
pub(super) fn explain_range(
    defs: &Defs,
    parts: &Parts,
    coal: f64,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let endurance = defs.military.ships.endurance_days;
    let mut sum = Sum::new(out);
    sum.add(Cause::Provisions, km_per_day(defs, parts) * endurance);
    let burn = explain_design(defs, parts, DesignStat::CoalBurn, None);
    if burn > 0.0 && defs.military.ships.fuel.is_some() {
        sum.scale(Cause::CoalAboard, (coal / burn / endurance).min(1.0));
    }
    sum.total()
}
