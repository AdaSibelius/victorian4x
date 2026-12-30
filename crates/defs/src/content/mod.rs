//! Static definitions: the `.ron` files of a data directory, validated once when loaded.

mod ai;
mod budget;
mod check;
mod companies;
mod definitions;
mod diplomacy;
mod economy;
mod error;
mod governance;
mod livelihoods;
mod military;
mod scenario;
mod schema;
mod start;

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use ron::extensions::Extensions;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

pub use ai::{AiDef, ArmamentRules, CampaignRules, ColonialPlans, IndustryPlans, StatecraftRules};
pub use budget::{
    AutomationRules, BankRules, BondRules, BudgetDef, RateRules, RateSteps, ReserveRules,
    SchoolRules,
};
pub use companies::{
    CarriedMode, CarrierRules, CharterRules, CompaniesDef, FoundingRules, GrowthRules, IndustryDef,
    MonopolyRules,
};
pub use diplomacy::{
    DiplomacyDef, FrontRules, PactRules, PactTerms, PeaceRules, PlayRules, RecoveryRules,
    RelationRules, SeaRules,
};
pub use economy::{
    Berths, EconomyDef, FreightRules, HarvestRules, IndustryRules, LaborRules, MarketRules,
    PopulationRules,
};
pub use error::{DefsError, Site};
pub use governance::{
    AdministrationRules, ColonizationRules, Creditor, GovernanceDef, LawDef, LawEffect, LawKind,
    LawSet, PerThousand, PoliticsRules, ResearchRules, ResearchShares, School, Stance,
    TariffInterest, TechBonus,
};
pub use livelihoods::{
    BuildingRules, EmigrationRules, LandRules, LivelihoodDef, OfficialRules, OwnerRules,
    RetrainingRules, ServiceRules, SlaveryRules, SoldierRules, TransportRules,
};
pub use military::{ArmyRules, MilitaryDef, ShipRules, SupplyRules, Yard};
pub use scenario::{
    Control, CountryDef, LinkDef, NoSuchCountry, NodeDef, Scenario, StartBuilding, StartPop,
};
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
use governance::RawGovernance;
use livelihoods::RawLivelihoods;
use military::RawMilitary;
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
    pub governance: GovernanceDef,
    pub military: MilitaryDef,
    pub diplomacy: DiplomacyDef,
    pub ai: AiDef,
    pub livelihoods: LivelihoodDef,
    pub budget: BudgetDef,
    pub companies: CompaniesDef,
}

impl Defs {
    /// A calendar and nothing else, for drivers that have no data directory.
    pub fn empty(start: Date) -> Self {
        let (goods, professions) = (IdVec::default(), IdVec::default());
        let (buildings, methods) = (IdVec::default(), IdVec::default());
        let (techs, groups) = (IdVec::default(), IdVec::default());
        let link_modes = IdVec::default();
        Self {
            economy: EconomyDef::standard(&goods, &professions, &buildings),
            governance: GovernanceDef::standard(&goods, &professions, &methods, &techs, &groups),
            military: MilitaryDef::standard(&goods, &buildings),
            diplomacy: DiplomacyDef::standard(),
            ai: AiDef::standard(),
            livelihoods: LivelihoodDef::standard(&professions),
            budget: BudgetDef::standard(),
            companies: CompaniesDef::standard(&goods, &buildings, &link_modes, &techs),
            goods,
            buildings,
            methods,
            techs,
            components: IdVec::default(),
            link_modes,
            professions,
            interest_groups: groups,
            scenario: Scenario {
                start,
                player: None,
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
    let economy: RawEconomy = read_or(dir, economy::FILE, economy::STANDARD)?;
    let governance: RawGovernance = read_or(dir, governance::FILE, governance::STANDARD)?;
    let military: RawMilitary = read_or(dir, military::FILE, military::STANDARD)?;
    let diplomacy: DiplomacyDef = read_or(dir, diplomacy::FILE, diplomacy::STANDARD)?;
    diplomacy.check()?;
    let ai: AiDef = read_or(dir, ai::FILE, ai::STANDARD)?;
    ai.check()?;
    let budget: BudgetDef = read_or(dir, budget::FILE, budget::STANDARD)?;
    budget.check()?;
    let livelihoods: RawLivelihoods = read_or(dir, livelihoods::FILE, livelihoods::STANDARD)?;

    let good_keys = Keys::collect(GOODS, &goods)?;
    let building_keys = Keys::collect(BUILDINGS, &buildings)?;
    let method_keys = Keys::collect(METHODS, &methods)?;
    let tech_keys = Keys::collect(TECHS, &techs)?;
    let _: Keys<ComponentId> = Keys::collect(COMPONENTS, &components)?;
    let link_mode_keys = Keys::collect(LINK_MODES, &link_modes)?;
    let profession_keys = Keys::collect(PROFESSIONS, &professions)?;
    let group_keys = Keys::collect(INTEREST_GROUPS, &interest_groups)?;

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
    let refs = governance::Refs {
        goods: &good_keys,
        professions: &profession_keys,
        methods: &method_keys,
        techs: &tech_keys,
        groups: &group_keys,
    };
    let governance = governance::link(governance, &refs)?;
    let military = military::link(military, &good_keys, &building_keys)?;
    let livelihoods = livelihoods::link(livelihoods, &profession_keys)?;
    let refs = companies::Refs {
        goods: &good_keys,
        buildings: &building_keys,
        modes: &link_mode_keys,
        techs: &tech_keys,
    };
    let companies = companies::read(dir, &refs)?;

    let refs = start::Refs {
        buildings: &building_keys,
        methods: &method_keys,
        techs: &tech_keys,
        link_modes: &link_mode_keys,
        professions: &profession_keys,
        building_defs: &buildings,
        tech_defs: &techs,
        laws: &Keys::collect(governance::FILE, &governance.laws)?,
        governance: &governance,
        budget: &budget,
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
        governance,
        military,
        diplomacy,
        ai,
        livelihoods,
        budget,
        companies,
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

/// Read an optional file, or its built-in text when the directory has none.
fn read_or<T: DeserializeOwned>(dir: &Path, file: &str, standard: &str) -> Result<T, DefsError> {
    match read(dir, file) {
        Err(DefsError::Read { path, source }) if source.kind() == ErrorKind::NotFound => {
            parse(standard, path)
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
