//! Which fleets and armies a country raises.

use defs::{
    Arm, BuildingId, ComponentId, ComponentKind, CountryId, Defs, DesignId, DesignStat, Part,
    Parts, WorldCommand,
};

use super::{budget, order};
use crate::economy;
use crate::forces;
use crate::state::State;

/// Order what is missing of each arm, as far as the money goes. One order at a time.
pub(super) fn arm(state: &mut State, defs: &Defs, country: CountryId) {
    for arm in [Arm::Armies, Arm::Ships] {
        let Some(yard) = free_yard(state, defs, country, arm) else {
            continue;
        };
        let parts = match arm {
            Arm::Armies => army_pattern(state, defs, country),
            Arm::Ships => ship_class(state, defs, country),
        };
        let Some(parts) = parts else { continue };
        let missing = wanted(state, defs, country, arm, &parts) - owned(state, defs, country, arm);
        let affordable = budget(state, defs, country) / cost(defs, &parts);
        let count = missing.floor().min(affordable.floor());
        if count < 1.0 {
            continue;
        }
        if let Some(design) = design(state, defs, country, parts) {
            let units = WorldCommand::OrderUnits {
                country,
                building: yard,
                design,
                count: count as u16,
            };
            order(state, defs, units);
        }
    }
}

/// The largest yard for an arm. `None` while any yard of the country builds for it.
fn free_yard(state: &State, defs: &Defs, country: CountryId, arm: Arm) -> Option<BuildingId> {
    let buildings = &state.buildings;
    let ours = |id: &BuildingId| {
        state.governor(buildings.node[*id]) == Some(country)
            && forces::can_build(state, defs, *id, arm).is_ok()
    };
    let yards: Vec<BuildingId> = buildings.node.ids().filter(ours).collect();
    let busy = |id: &BuildingId| state.forces.yards.get(id).is_some_and(|q| !q.is_empty());
    if yards.iter().any(busy) {
        return None;
    }
    yards.into_iter().max_by_key(|id| buildings.level[*id])
}

/// Units of a design that would bring an arm to the strength that suits the country's people.
fn wanted(state: &State, defs: &Defs, country: CountryId, arm: Arm, parts: &Parts) -> f64 {
    let rules = &defs.ai.armament;
    let thousands = economy::explain_population(state, country, None) / 1000.0;
    let peace = match arm {
        Arm::Armies => {
            let soldiers = forces::explain_design(defs, parts, DesignStat::Soldiers, None);
            rules.soldiers_per_thousand * thousands / soldiers
        }
        Arm::Ships => rules.ships_per_thousand * thousands,
    };
    if state.diplomacy.role_of(country).is_some() {
        peace * rules.wartime
    } else {
        peace
    }
}

/// Ships or armies in service, whatever is left of them.
fn owned(state: &State, defs: &Defs, country: CountryId, arm: Arm) -> f64 {
    let formations = &state.forces.formations;
    let ours = formations
        .country
        .ids()
        .filter(|id| formations.country[*id] == country && forces::arm_of(state, defs, *id) == arm);
    ours.map(|id| f64::from(formations.count[id])).sum()
}

/// Pounds at base prices.
fn cost(defs: &Defs, parts: &Parts) -> f64 {
    let goods = defs.goods.ids();
    goods
        .map(|good| {
            let units = forces::explain_design(defs, parts, DesignStat::Cost(good), None);
            units * defs.goods[good].base_price
        })
        .sum()
}

/// The saved design with these parts, saved now if there is none.
fn design(state: &mut State, defs: &Defs, country: CountryId, parts: Parts) -> Option<DesignId> {
    let find = |state: &State| {
        let designs = &state.forces.designs;
        let mut ids = designs.country.ids();
        ids.find(|id| designs.country[*id] == country && designs.parts[*id] == parts)
    };
    find(state).or_else(|| {
        order(state, defs, WorldCommand::SaveDesign { country, parts });
        find(state)
    })
}

/// Every component of some kind that a country can use, with what makes it good. The best comes
/// first, and among equals the one listed first.
fn known(
    state: &State,
    defs: &Defs,
    country: CountryId,
    merit: impl Fn(ComponentKind) -> Option<f64>,
) -> Vec<ComponentId> {
    let techs = &state.countries.techs[country];
    let components = defs.components.ids().filter(|id| {
        let needed = defs.components[*id].unlocked_by;
        needed.is_none_or(|tech| techs.contains(&tech))
    });
    let mut found: Vec<(f64, ComponentId)> = components
        .filter_map(|id| merit(defs.components[id].kind).map(|merit| (merit, id)))
        .collect();
    found.sort_by(|(a, _), (b, _)| b.total_cmp(a));
    found.into_iter().map(|(_, id)| id).collect()
}

fn part(component: ComponentId, count: u16) -> Part {
    Part { component, count }
}

/// The infantry and artillery with the most firepower.
fn army_pattern(state: &State, defs: &Defs, country: CountryId) -> Option<Parts> {
    let rules = &defs.ai.armament;
    let infantry = known(state, defs, country, |kind| match kind {
        ComponentKind::Infantry { firepower, .. } => Some(firepower),
        _ => None,
    });
    let artillery = known(state, defs, country, |kind| match kind {
        ComponentKind::Artillery { firepower, .. } => Some(firepower),
        _ => None,
    });
    let mut parts = vec![part(*infantry.first()?, rules.infantry)];
    if let Some(battery) = artillery.first().filter(|_| rules.artillery > 0) {
        parts.push(part(*battery, rules.artillery));
    }
    Parts::new(&parts)
}

/// Of all combinations of hull, engine, and armor with as many of the best guns as they carry, the
/// one with the most fighting power. Among equals the cheapest.
fn ship_class(state: &State, defs: &Defs, country: CountryId) -> Option<Parts> {
    let known = |merit: fn(ComponentKind) -> Option<f64>| known(state, defs, country, merit);
    let hulls = known(|kind| match kind {
        ComponentKind::Hull { capacity } => Some(capacity),
        _ => None,
    });
    let engines = known(|kind| match kind {
        ComponentKind::Engine { horsepower, .. } => Some(horsepower),
        _ => None,
    });
    let armor = known(|kind| match kind {
        ComponentKind::Armor { rating, .. } => Some(rating),
        _ => None,
    });
    let bunkers = known(|kind| match kind {
        ComponentKind::Bunker { coal_tons, .. } => Some(coal_tons),
        _ => None,
    });
    let guns = known(|kind| match kind {
        ComponentKind::Gun { firepower, .. } => Some(firepower),
        _ => None,
    });
    let gun = *guns.first()?;
    let mut classes: Vec<Parts> = Vec::new();
    for hull in hulls {
        for engine in &engines {
            for belt in armor.iter().map(Some).chain([None]) {
                let mut parts = vec![part(hull, 1), part(*engine, 1)];
                if burns_coal(defs, *engine) {
                    parts.extend(bunkers.first().map(|bunker| part(*bunker, 1)));
                }
                parts.extend(belt.map(|belt| part(*belt, 1)));
                classes.extend(armed(defs, &parts, gun));
            }
        }
    }
    let power = |parts: &Parts| {
        let stat = |stat| forces::explain_design(defs, parts, stat, None);
        stat(DesignStat::Firepower)
            * (1.0 + defs.diplomacy.seas.armor_weight * stat(DesignStat::Armor))
    };
    classes.into_iter().min_by(|a, b| {
        let stronger = power(b).total_cmp(&power(a));
        stronger.then_with(|| cost(defs, a).total_cmp(&cost(defs, b)))
    })
}

fn burns_coal(defs: &Defs, engine: ComponentId) -> bool {
    let kind = defs.components[engine].kind;
    matches!(kind, ComponentKind::Engine { coal_tons_per_day, .. } if coal_tons_per_day > 0.0)
}

/// A ship of these parts with as many guns as the rules say and its hull carries.
fn armed(defs: &Defs, parts: &[Part], gun: ComponentId) -> Option<Parts> {
    (1..=defs.ai.armament.guns).rev().find_map(|guns| {
        let mut all = parts.to_vec();
        all.push(part(gun, guns));
        let all = Parts::new(&all)?;
        forces::check_parts(defs, &all).is_ok().then_some(all)
    })
}
