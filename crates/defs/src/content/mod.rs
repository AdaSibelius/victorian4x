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
mod pressure;
mod read;
mod scenario;
mod schema;
mod start;
mod start_country;
mod start_forces;

use std::path::Path;

use serde::{Deserialize, Serialize};

pub use ai::{
    AiDef, ArmamentRules, CampaignRules, CharterPlans, ColonialPlans, CompanyPlans, CrisisPlans,
    IndustryPlans, ReformPlans, StatecraftRules, SubsidyPlans,
};
pub use budget::{
    AutomationRules, BankRules, BondRules, BudgetDef, RateRules, RateSteps, ReserveRules,
    SchoolRules,
};
pub use companies::{
    CarriedMode, CarrierRules, CharterRules, CompaniesDef, FoundingRules, GrowthRules, IndustryDef,
    MonopolyRules,
};
pub use diplomacy::{
    BlocRules, CrisisRules, DiplomacyDef, FrontRules, PactRules, PactTerms, PeaceRules, PlayRules,
    RecoveryRules, RelationRules, SeaRules,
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
pub use pressure::PressureRules;
pub use scenario::{
    Control, CountryDef, LinkDef, NoSuchCountry, NodeDef, Scenario, StartBuilding, StartForce,
    StartPop, WeeklyBudget,
};
pub use schema::{
    Amount, BuildingDef, ComponentDef, ComponentKind, GoodDef, InterestGroupDef, LinkModeDef,
    MethodDef, ProfessionDef, Staff, Support, TechBranch, TechDef,
};

use crate::{
    BuildingTypeId, ComponentId, Date, GoodId, IdVec, IgId, LinkModeId, MethodId, ProfessionId,
    TechId,
};
use check::Keys;
use definitions::{
    RawBuilding, RawComponent, RawInterestGroup, RawLinkMode, RawMethod, RawProfession, RawTech,
};
use economy::RawEconomy;
use governance::RawGovernance;
use livelihoods::RawLivelihoods;
use military::RawMilitary;
use read::{link, read, read_or};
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
                forces: Vec::new(),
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
    let component_keys = Keys::collect(COMPONENTS, &components)?;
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
        components: &component_keys,
        component_defs: &components,
        link_mode_defs: &link_modes,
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
