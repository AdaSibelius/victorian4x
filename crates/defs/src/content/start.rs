//! Checks and links the scenario against the other definitions.

use super::budget::BudgetDef;
use super::check::{Entry, Keys};
use super::error::DefsError;
use super::governance::GovernanceDef;
use super::scenario::{
    Control, CountryDef, LinkDef, NodeDef, RawScenario, Scenario, StartBuilding, StartPop,
};
use super::schema::{BuildingDef, ComponentDef, LinkModeDef, TechDef};
use super::start_forces;
use crate::{
    BuildingTypeId, ComponentId, CountryId, IdVec, LawEffect, LawId, LinkModeId, MethodId, NodeId,
    ProfessionId, TechId,
};

/// What the scenario refers to.
pub(super) struct Refs<'a> {
    pub(super) buildings: &'a Keys<BuildingTypeId>,
    pub(super) methods: &'a Keys<MethodId>,
    pub(super) techs: &'a Keys<TechId>,
    pub(super) link_modes: &'a Keys<LinkModeId>,
    pub(super) professions: &'a Keys<ProfessionId>,
    pub(super) components: &'a Keys<ComponentId>,
    pub(super) component_defs: &'a IdVec<ComponentId, ComponentDef>,
    pub(super) link_mode_defs: &'a IdVec<LinkModeId, LinkModeDef>,
    pub(super) building_defs: &'a IdVec<BuildingTypeId, BuildingDef>,
    pub(super) tech_defs: &'a IdVec<TechId, TechDef>,
    pub(super) laws: &'a Keys<LawId>,
    pub(super) governance: &'a GovernanceDef,
    pub(super) budget: &'a BudgetDef,
}

pub(super) fn scenario(
    file: &'static str,
    raw: RawScenario,
    refs: &Refs,
) -> Result<Scenario, DefsError> {
    let countries: Keys<CountryId> = Keys::collect(file, &raw.countries)?;
    let nodes: Keys<NodeId> = Keys::collect(file, &raw.nodes)?;

    let node_defs = raw
        .nodes
        .into_iter()
        .map(|raw| node(file, raw, &countries))
        .collect::<Result<IdVec<NodeId, _>, _>>()?;
    let country_defs = raw
        .countries
        .into_iter()
        .map(|raw| country(file, raw, &countries, &nodes, &node_defs, refs))
        .collect::<Result<_, _>>()?;

    let at = Entry {
        file,
        entry: "player",
    };
    let mut scenario = Scenario {
        start: raw.start,
        player: at.optional_id("player", &countries, raw.player.as_ref())?,
        countries: country_defs,
        nodes: node_defs,
        links: each(file, "link", raw.links, |at, raw| {
            link(at, raw, &nodes, refs)
        })?
        .into_iter()
        .collect(),
        buildings: each(file, "building", raw.buildings, |at, raw| {
            building(at, raw, &nodes, refs)
        })?,
        pops: each(file, "pop", raw.pops, |at, raw| pop(at, raw, &nodes, refs))?,
        forces: Vec::new(),
    };
    no_repeats(
        file,
        "link",
        scenario
            .links
            .iter()
            .map(|l| (l.from.min(l.to), l.from.max(l.to), l.mode)),
    )?;
    no_repeats(
        file,
        "building",
        scenario.buildings.iter().map(|b| (b.node, b.building)),
    )?;
    no_repeats(
        file,
        "pop",
        scenario
            .pops
            .iter()
            .map(|p| (p.node, p.profession, p.enslaved)),
    )?;
    for (index, pop) in scenario.pops.iter().enumerate() {
        let entry = &position("pop", index);
        lawful(Entry { file, entry }, pop, &scenario, refs)?;
    }
    scenario.forces = each(file, "force", raw.forces, |at, raw| {
        start_forces::force(at, raw, &nodes, &scenario, refs)
    })?;
    Ok(scenario)
}

/// Links, buildings, and pops have no key, so errors name them by position, counted from 1.
fn position(list: &str, index: usize) -> String {
    format!("{list} {}", index + 1)
}

fn each<R, T>(
    file: &'static str,
    list: &str,
    raw: Vec<R>,
    convert: impl Fn(Entry, R) -> Result<T, DefsError>,
) -> Result<Vec<T>, DefsError> {
    raw.into_iter()
        .enumerate()
        .map(|(index, raw)| {
            let entry = &position(list, index);
            convert(Entry { file, entry }, raw)
        })
        .collect()
}

fn no_repeats<K: Ord>(
    file: &'static str,
    list: &str,
    identities: impl Iterator<Item = K>,
) -> Result<(), DefsError> {
    let mut seen = std::collections::BTreeSet::new();
    for (index, identity) in identities.enumerate() {
        if !seen.insert(identity) {
            let entry = &position(list, index);
            let site = Entry { file, entry }.site();
            return Err(DefsError::Duplicate { site });
        }
    }
    Ok(())
}

fn node(
    file: &'static str,
    raw: NodeDef<String>,
    countries: &Keys<CountryId>,
) -> Result<NodeDef, DefsError> {
    let entry = &raw.key;
    let at = Entry { file, entry };
    at.finite("position", raw.position.0)?;
    at.finite("position", raw.position.1)?;
    let control = match &raw.control {
        Control::Country(key) => Control::Country(at.id("control", countries, key)?),
        Control::Frontier => Control::Frontier,
    };
    Ok(NodeDef {
        position: raw.position,
        control,
        plots: raw.plots,
        key: raw.key,
        name: raw.name,
    })
}

/// Nobody is enslaved where a country forbids it. Without a country, there is no law.
fn lawful(at: Entry, pop: &StartPop, scenario: &Scenario, refs: &Refs) -> Result<(), DefsError> {
    let Control::Country(country) = scenario.nodes[pop.node].control else {
        return Ok(());
    };
    let laws = refs.governance.laws_of(&scenario.countries[country]);
    let slavery = LawEffect::Labor { slavery: true };
    if pop.enslaved && refs.governance.laws[laws.labor].effect != slavery {
        return Err(DefsError::EnslavedAgainstTheLaw { site: at.site() });
    }
    Ok(())
}

fn country(
    file: &'static str,
    raw: CountryDef<String, String, String>,
    countries: &Keys<CountryId>,
    nodes: &Keys<NodeId>,
    node_defs: &IdVec<NodeId, NodeDef>,
    refs: &Refs,
) -> Result<CountryDef, DefsError> {
    let entry = &raw.key;
    let at = Entry { file, entry };
    at.not_negative("treasury", raw.treasury)?;

    let capital = at.id("capital", nodes, &raw.capital)?;
    let own_id = at.id("key", countries, &raw.key)?;
    if node_defs[capital].control != Control::Country(own_id) {
        return Err(DefsError::CapitalNotControlled {
            site: at.site(),
            node: raw.capital,
        });
    }

    let techs = at.ids("techs", refs.techs, &raw.techs)?;
    for tech in techs.iter().map(|id| &refs.tech_defs[*id]) {
        if let Some(missing) = tech.requires.iter().find(|id| !techs.contains(id)) {
            return Err(DefsError::MissingPrerequisite {
                site: at.site(),
                tech: tech.key.clone(),
                missing: refs.tech_defs[*missing].key.clone(),
            });
        }
    }
    let laws = at.ids("laws", refs.laws, &raw.laws)?;
    for (law, key) in laws.iter().zip(&raw.laws) {
        if refs.governance.laws[*law].unlocked_by.is_some() {
            return Err(DefsError::NotAStartingLaw {
                site: at.site(),
                field: "laws",
                law: key.clone(),
            });
        }
    }
    let kinds = laws
        .iter()
        .map(|law| refs.governance.laws[*law].effect.kind());
    at.distinct("laws", kinds)?;
    at.distinct("rates", raw.rates.iter().map(|(rate, _)| *rate))?;
    for (rate, value) in &raw.rates {
        let rules = refs.budget.rates[*rate];
        at.not_below("rates", *value, rules.least)?;
        at.not_below("rates", rules.most, *value)?;
    }
    Ok(CountryDef {
        laws,
        rates: raw.rates,
        capital,
        treasury: raw.treasury,
        techs,
        key: raw.key,
        name: raw.name,
    })
}

fn link(
    at: Entry,
    raw: LinkDef<String, String>,
    nodes: &Keys<NodeId>,
    refs: &Refs,
) -> Result<LinkDef, DefsError> {
    let from = at.id("from", nodes, &raw.from)?;
    let to = at.id("to", nodes, &raw.to)?;
    if from == to {
        return Err(DefsError::LinkToSelf { site: at.site() });
    }
    at.positive("distance_km", raw.distance_km)?;
    at.positive("level", raw.level.into())?;
    Ok(LinkDef {
        from,
        to,
        mode: at.id("mode", refs.link_modes, &raw.mode)?,
        distance_km: raw.distance_km,
        level: raw.level,
    })
}

fn building(
    at: Entry,
    raw: StartBuilding<String, String, String>,
    nodes: &Keys<NodeId>,
    refs: &Refs,
) -> Result<StartBuilding, DefsError> {
    let building = at.id("building", refs.buildings, &raw.building)?;
    let method = at.id("method", refs.methods, &raw.method)?;
    if !refs.building_defs[building].methods.contains(&method) {
        return Err(DefsError::MethodNotOffered {
            site: at.site(),
            method: raw.method,
        });
    }
    at.positive("level", raw.level.into())?;
    Ok(StartBuilding {
        node: at.id("node", nodes, &raw.node)?,
        building,
        method,
        level: raw.level,
    })
}

fn pop(
    at: Entry,
    raw: StartPop<String, String>,
    nodes: &Keys<NodeId>,
    refs: &Refs,
) -> Result<StartPop, DefsError> {
    at.positive("size", raw.size.into())?;
    Ok(StartPop {
        node: at.id("node", nodes, &raw.node)?,
        profession: at.id("profession", refs.professions, &raw.profession)?,
        size: raw.size,
        enslaved: raw.enslaved,
    })
}
