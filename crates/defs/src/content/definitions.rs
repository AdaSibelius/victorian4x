//! Checks and links every definition file except the scenario.

use super::check::{Entry, Keys};
use super::error::DefsError;
use super::schema::{
    BuildingDef, ComponentDef, ComponentKind, GoodDef, InterestGroupDef, LinkModeDef, MethodDef,
    ProfessionDef, Staff, Support, TechDef,
};
use crate::{GoodId, Id, IdVec, MethodId, ProfessionId, TechId};

pub(super) type RawBuilding = BuildingDef<String, String>;
pub(super) type RawMethod = MethodDef<String, String, String>;
pub(super) type RawTech = TechDef<String>;
pub(super) type RawComponent = ComponentDef<String, String>;
pub(super) type RawLinkMode = LinkModeDef<String, String>;
pub(super) type RawProfession = ProfessionDef<String>;
pub(super) type RawInterestGroup = InterestGroupDef<String>;

pub(super) fn good(at: Entry, raw: GoodDef) -> Result<GoodDef, DefsError> {
    at.positive("base_price", raw.base_price)?;
    at.positive("tons_per_unit", raw.tons_per_unit)?;
    Ok(raw)
}

pub(super) fn building(
    at: Entry,
    raw: RawBuilding,
    goods: &Keys<GoodId>,
    methods: &Keys<MethodId>,
) -> Result<BuildingDef, DefsError> {
    at.positive("construction_days", raw.construction_days.into())?;
    if raw.methods.is_empty() {
        let (site, field) = (at.site(), "methods");
        return Err(DefsError::Empty { site, field });
    }
    Ok(BuildingDef {
        construction_cost: at.amounts("construction_cost", goods, &raw.construction_cost)?,
        construction_days: raw.construction_days,
        methods: at.ids("methods", methods, &raw.methods)?,
        key: raw.key,
        name: raw.name,
    })
}

pub(super) fn method(
    at: Entry,
    raw: RawMethod,
    goods: &Keys<GoodId>,
    professions: &Keys<ProfessionId>,
    techs: &Keys<TechId>,
) -> Result<MethodDef, DefsError> {
    let workforce = raw
        .workforce
        .iter()
        .map(|staff| {
            at.positive("workforce", staff.workers.into())?;
            Ok(Staff {
                profession: at.id("workforce", professions, &staff.profession)?,
                workers: staff.workers,
            })
        })
        .collect::<Result<Vec<_>, DefsError>>()?;
    at.distinct("workforce", workforce.iter().map(|s| s.profession))?;
    Ok(MethodDef {
        inputs: at.amounts("inputs", goods, &raw.inputs)?,
        outputs: at.amounts("outputs", goods, &raw.outputs)?,
        workforce,
        equipment: at.amounts("equipment", goods, &raw.equipment)?,
        unlocked_by: at.optional_id("unlocked_by", techs, raw.unlocked_by.as_ref())?,
        key: raw.key,
        name: raw.name,
    })
}

pub(super) fn tech(at: Entry, raw: RawTech, techs: &Keys<TechId>) -> Result<TechDef, DefsError> {
    at.era("era", raw.era, super::schema::MAX_ERA)?;
    at.positive("cost", raw.cost)?;
    Ok(TechDef {
        branch: raw.branch,
        era: raw.era,
        cost: raw.cost,
        requires: at.ids("requires", techs, &raw.requires)?,
        key: raw.key,
        name: raw.name,
    })
}

/// Every tech must be reachable by researching its requirements first, and no tech may require
/// a tech from a later era.
pub(super) fn tech_order(
    file: &'static str,
    techs: &IdVec<TechId, TechDef>,
) -> Result<(), DefsError> {
    for tech in techs.iter() {
        for &req in &tech.requires {
            let req_def = &techs[req];
            if req_def.era > tech.era {
                let site = Entry {
                    file,
                    entry: &tech.key,
                }
                .site();
                return Err(DefsError::TechEraOrder {
                    site,
                    era: tech.era,
                    requires: req_def.key.clone(),
                    req_era: req_def.era,
                });
            }
        }
    }
    let mut reachable = vec![false; techs.len()];
    loop {
        let ready: Vec<usize> = techs
            .iter()
            .enumerate()
            .filter(|(index, _)| !reachable[*index])
            .filter(|(_, tech)| tech.requires.iter().all(|id| reachable[id.index()]))
            .map(|(index, _)| index)
            .collect();
        if ready.is_empty() {
            break;
        }
        for index in ready {
            reachable[index] = true;
        }
    }
    match techs.iter().zip(reachable).find(|(_, ok)| !ok) {
        Some((tech, _)) => {
            let entry = &tech.key;
            let site = Entry { file, entry }.site();
            Err(DefsError::TechCycle { site })
        }
        None => Ok(()),
    }
}

pub(super) fn component(
    at: Entry,
    raw: RawComponent,
    goods: &Keys<GoodId>,
    techs: &Keys<TechId>,
) -> Result<ComponentDef, DefsError> {
    component_numbers(at, raw.kind)?;
    Ok(ComponentDef {
        kind: raw.kind,
        cost: at.amounts("cost", goods, &raw.cost)?,
        unlocked_by: at.optional_id("unlocked_by", techs, raw.unlocked_by.as_ref())?,
        key: raw.key,
        name: raw.name,
    })
}

fn component_numbers(at: Entry, kind: ComponentKind) -> Result<(), DefsError> {
    let numbers = match kind {
        ComponentKind::Hull { capacity } => vec![("capacity", capacity)],
        ComponentKind::Engine {
            tons,
            horsepower,
            coal_tons_per_day,
        } => {
            // Sails burn no coal.
            at.not_negative("coal_tons_per_day", coal_tons_per_day)?;
            vec![("tons", tons), ("horsepower", horsepower)]
        }
        ComponentKind::Armor { tons, rating } => vec![("tons", tons), ("rating", rating)],
        ComponentKind::Gun { tons, firepower } => vec![("tons", tons), ("firepower", firepower)],
        ComponentKind::Bunker { tons, coal_tons } => {
            vec![("tons", tons), ("coal_tons", coal_tons)]
        }
        ComponentKind::Infantry {
            soldiers,
            firepower,
        }
        | ComponentKind::Artillery {
            soldiers,
            firepower,
        } => vec![("soldiers", soldiers.into()), ("firepower", firepower)],
    };
    numbers
        .into_iter()
        .try_for_each(|(field, value)| at.positive(field, value))
}

pub(super) fn link_mode(
    at: Entry,
    raw: RawLinkMode,
    goods: &Keys<GoodId>,
    techs: &Keys<TechId>,
) -> Result<LinkModeDef, DefsError> {
    at.positive("capacity_per_level", raw.capacity_per_level)?;
    at.positive("cost_per_ton_km", raw.cost_per_ton_km)?;
    at.positive("km_per_day", raw.km_per_day)?;
    Ok(LinkModeDef {
        sea: raw.sea,
        capacity_per_level: raw.capacity_per_level,
        cost_per_ton_km: raw.cost_per_ton_km,
        km_per_day: raw.km_per_day,
        upgrade_cost: at.amounts("upgrade_cost", goods, &raw.upgrade_cost)?,
        unlocked_by: at.optional_id("unlocked_by", techs, raw.unlocked_by.as_ref())?,
        key: raw.key,
        name: raw.name,
    })
}

pub(super) fn profession(
    at: Entry,
    raw: RawProfession,
    goods: &Keys<GoodId>,
) -> Result<ProfessionDef, DefsError> {
    if raw.basic_needs.is_empty() {
        let (site, field) = (at.site(), "basic_needs");
        return Err(DefsError::Empty { site, field });
    }
    Ok(ProfessionDef {
        basic_needs: at.amounts("basic_needs", goods, &raw.basic_needs)?,
        luxury_needs: at.amounts("luxury_needs", goods, &raw.luxury_needs)?,
        key: raw.key,
        name: raw.name,
    })
}

pub(super) fn interest_group(
    at: Entry,
    raw: RawInterestGroup,
    professions: &Keys<ProfessionId>,
) -> Result<InterestGroupDef, DefsError> {
    let support = raw
        .support
        .iter()
        .map(|support| {
            at.positive("support", support.weight)?;
            Ok(Support {
                profession: at.id("support", professions, &support.profession)?,
                weight: support.weight,
            })
        })
        .collect::<Result<Vec<_>, DefsError>>()?;
    at.distinct("support", support.iter().map(|s| s.profession))?;
    Ok(InterestGroupDef {
        support,
        key: raw.key,
        name: raw.name,
    })
}
