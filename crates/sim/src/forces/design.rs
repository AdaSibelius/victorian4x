//! What a design can do and what it costs, from its parts alone.

use std::collections::BTreeSet;

use defs::{Arm, Cause, ComponentDef, ComponentKind, Defs, DesignStat, Parts, Term};

use crate::explain::Sum;

const KM_PER_NAUTICAL_MILE: f64 = 1.852;

/// Why parts make no ship or army.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DesignFlaw {
    #[error("there is no such component")]
    UnknownComponent,
    #[error("a design needs at least one component")]
    NoParts,
    #[error("a component is listed with a count of zero")]
    ZeroCount,
    #[error("a component is listed twice")]
    ListedTwice,
    #[error("ships and armies cannot share a design")]
    MixedArms,
    #[error("a ship needs exactly one hull")]
    NotOneHull,
    #[error("a ship needs an engine or sails")]
    NoEngine,
    #[error("an engine that burns coal needs a bunker")]
    NoBunker,
    #[error("the parts weigh more than the hull can carry")]
    Overloaded,
}

/// What the parts would be a design of. Whether their techs are known is another question.
pub(crate) fn check(defs: &Defs, parts: &Parts) -> Result<Arm, DesignFlaw> {
    let mut arms = None;
    let (mut seen, mut hulls, mut capacity) = (BTreeSet::new(), 0_u32, 0.0);
    let (mut engine, mut burns, mut bunker) = (false, false, false);
    for part in parts.iter() {
        let def = defs.components.get(part.component);
        let kind = def.ok_or(DesignFlaw::UnknownComponent)?.kind;
        if part.count == 0 {
            return Err(DesignFlaw::ZeroCount);
        }
        if !seen.insert(part.component) {
            return Err(DesignFlaw::ListedTwice);
        }
        if *arms.get_or_insert(kind.arm()) != kind.arm() {
            return Err(DesignFlaw::MixedArms);
        }
        match kind {
            ComponentKind::Hull { capacity: tons } => {
                hulls += u32::from(part.count);
                capacity = tons;
            }
            ComponentKind::Engine {
                coal_tons_per_day, ..
            } => {
                engine = true;
                burns |= coal_tons_per_day > 0.0;
            }
            ComponentKind::Bunker { .. } => bunker = true,
            _ => {}
        }
    }
    let arm = arms.ok_or(DesignFlaw::NoParts)?;
    if arm == Arm::Armies {
        return Ok(arm);
    }
    if hulls != 1 {
        return Err(DesignFlaw::NotOneHull);
    }
    if !engine {
        return Err(DesignFlaw::NoEngine);
    }
    if burns && !bunker {
        return Err(DesignFlaw::NoBunker);
    }
    if explain_design(defs, parts, DesignStat::Load, None) > capacity {
        return Err(DesignFlaw::Overloaded);
    }
    Ok(arm)
}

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
