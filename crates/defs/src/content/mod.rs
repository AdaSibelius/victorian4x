//! Static definitions: the `.ron` files of a data directory, validated once when loaded.

mod check;
mod definitions;
mod economy;
mod error;
mod scenario;
mod schema;
mod start;

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use ron::extensions::Extensions;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

pub use economy::{
    Berths, EconomyDef, FreightRules, HarvestRules, IndustryRules, LaborRules, MarketRules,
    PopulationRules, StateRules,
};
pub use error::{DefsError, Site};
pub use scenario::{Control, CountryDef, LinkDef, NodeDef, Scenario, StartBuilding, StartPop};
pub use schema::{
    Amount, BuildingDef, ComponentDef, ComponentKind, GoodDef, InterestGroupDef, LinkModeDef,
    MethodDef, ProfessionDef, Staff, Support, TechBranch, TechDef,
};

use crate::{
    BuildingTypeId, ComponentId, Date, GoodId, IdVec, IgId, LinkModeId, MethodId, ProfessionId,
    TechId,
};
use check::{Entry, Keyed, Keys};
use definitions::{
    RawBuilding, RawComponent, RawInterestGroup, RawLinkMode, RawMethod, RawProfession, RawTech,
};
use economy::RawEconomy;
use scenario::RawScenario;

/// Every definition, with IDs numbered in file order. All references are valid when it comes
/// from [`load_defs`]. Saves contain it, so changing a definition's shape is a save change.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Defs {
    pub goods: IdVec<GoodId, GoodDef>,
    pub buildings: IdVec<BuildingTypeId, BuildingDef>,
    pub methods: IdVec<MethodId, MethodDef>,
    pub techs: IdVec<TechId, TechDef>,
    pub components: IdVec<ComponentId, ComponentDef>,
    pub link_modes: IdVec<LinkModeId, LinkModeDef>,
    pub professions: IdVec<ProfessionId, ProfessionDef>,
    pub interest_groups: IdVec<IgId, InterestGroupDef>,
    pub scenario: Scenario,
    pub economy: EconomyDef,
}

impl Defs {
    /// A calendar and nothing else, for drivers that have no data directory.
    pub fn empty(start: Date) -> Self {
        let (goods, professions) = (IdVec::default(), IdVec::default());
        let buildings = IdVec::default();
        Self {
            economy: EconomyDef::standard(&goods, &professions, &buildings),
            goods,
            buildings,
            methods: IdVec::default(),
            techs: IdVec::default(),
            components: IdVec::default(),
            link_modes: IdVec::default(),
            professions,
            interest_groups: IdVec::default(),
            scenario: Scenario {
                start,
                countries: IdVec::default(),
                nodes: IdVec::default(),
                links: IdVec::default(),
                buildings: Vec::new(),
                pops: Vec::new(),
            },
        }
    }
}

const GOODS: &str = "goods.ron";
const BUILDINGS: &str = "buildings.ron";
const METHODS: &str = "methods.ron";
const TECHS: &str = "techs.ron";
const COMPONENTS: &str = "components.ron";
const LINK_MODES: &str = "link_modes.ron";
const PROFESSIONS: &str = "professions.ron";
const INTEREST_GROUPS: &str = "interest_groups.ron";
const SCENARIO: &str = "scenario.ron";

/// Read and validate every definition file in `dir`, stopping at the first problem.
pub fn load_defs(dir: &Path) -> Result<Defs, DefsError> {
    let goods: Vec<GoodDef> = read(dir, GOODS)?;
    let buildings: Vec<RawBuilding> = read(dir, BUILDINGS)?;
    let methods: Vec<RawMethod> = read(dir, METHODS)?;
    let techs: Vec<RawTech> = read(dir, TECHS)?;
    let components: Vec<RawComponent> = read(dir, COMPONENTS)?;
    let link_modes: Vec<RawLinkMode> = read(dir, LINK_MODES)?;
    let professions: Vec<RawProfession> = read(dir, PROFESSIONS)?;
    let interest_groups: Vec<RawInterestGroup> = read(dir, INTEREST_GROUPS)?;
    let scenario: RawScenario = read(dir, SCENARIO)?;
    let economy: RawEconomy = read_economy(dir)?;

    let good_keys = Keys::collect(GOODS, &goods)?;
    let building_keys = Keys::collect(BUILDINGS, &buildings)?;
    let method_keys = Keys::collect(METHODS, &methods)?;
    let tech_keys = Keys::collect(TECHS, &techs)?;
    let _: Keys<ComponentId> = Keys::collect(COMPONENTS, &components)?;
    let link_mode_keys = Keys::collect(LINK_MODES, &link_modes)?;
    let profession_keys = Keys::collect(PROFESSIONS, &professions)?;
    let _: Keys<IgId> = Keys::collect(INTEREST_GROUPS, &interest_groups)?;

    let goods = link(GOODS, goods, definitions::good)?;
    let buildings = link(BUILDINGS, buildings, |at, raw| {
        definitions::building(at, raw, &good_keys, &method_keys)
    })?;
    let methods = link(METHODS, methods, |at, raw| {
        definitions::method(at, raw, &good_keys, &profession_keys, &tech_keys)
    })?;
    let techs = link(TECHS, techs, |at, raw| {
        definitions::tech(at, raw, &tech_keys)
    })?;
    definitions::tech_order(TECHS, &techs)?;
    let components = link(COMPONENTS, components, |at, raw| {
        definitions::component(at, raw, &good_keys, &tech_keys)
    })?;
    let link_modes = link(LINK_MODES, link_modes, |at, raw| {
        definitions::link_mode(at, raw, &good_keys, &tech_keys)
    })?;
    let professions = link(PROFESSIONS, professions, |at, raw| {
        definitions::profession(at, raw, &good_keys)
    })?;
    let interest_groups = link(INTEREST_GROUPS, interest_groups, |at, raw| {
        definitions::interest_group(at, raw, &profession_keys)
    })?;

    let economy = economy::link(economy, &good_keys, &profession_keys, &building_keys)?;

    let refs = start::Refs {
        buildings: &building_keys,
        methods: &method_keys,
        techs: &tech_keys,
        link_modes: &link_mode_keys,
        professions: &profession_keys,
        building_defs: &buildings,
        tech_defs: &techs,
    };
    let scenario = start::scenario(SCENARIO, scenario, &refs)?;
    Ok(Defs {
        goods,
        buildings,
        methods,
        techs,
        components,
        link_modes,
        professions,
        interest_groups,
        scenario,
        economy,
    })
}

fn read<T: DeserializeOwned>(dir: &Path, file: &str) -> Result<T, DefsError> {
    let path = dir.join(file);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(source) => return Err(DefsError::Read { path, source }),
    };
    parse(&text, path)
}

/// The one optional file: most data directories keep the built-in economy.
fn read_economy(dir: &Path) -> Result<RawEconomy, DefsError> {
    match read(dir, economy::FILE) {
        Err(DefsError::Read { path, source }) if source.kind() == ErrorKind::NotFound => {
            parse(economy::STANDARD, path)
        }
        other => other,
    }
}

fn parse<T: DeserializeOwned>(text: &str, path: PathBuf) -> Result<T, DefsError> {
    // Lets files write `unlocked_by: "steam_power"` without `Some(...)`.
    ron::Options::default()
        .with_default_extension(Extensions::IMPLICIT_SOME)
        .from_str(text)
        .map_err(|source| DefsError::Parse {
            path,
            source: Box::new(source),
        })
}

/// Convert the entries of a keyed file in order, so positions become IDs.
fn link<R: Keyed, T, I>(
    file: &'static str,
    raw: Vec<R>,
    convert: impl Fn(Entry, R) -> Result<T, DefsError>,
) -> Result<IdVec<I, T>, DefsError> {
    raw.into_iter()
        .map(|raw| {
            let entry = &raw.key().to_owned();
            convert(Entry { file, entry }, raw)
        })
        .collect()
}
