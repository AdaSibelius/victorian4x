//! Version 14 (#19): countries that start without debts, and no chance of abolition among the rules
//! of rivals. Types whose shape has not changed since are used as they are; whoever changes one must
//! copy the old shape here first.

use std::sync::Arc;

use defs::{
    AiDef, ArmamentRules, BudgetDef, BuildingDef, BuildingTypeId, CampaignRules, ColonialPlans,
    CompaniesDef, ComponentDef, ComponentId, CountryDef, CountryId, CrisisPlans, Date, Defs,
    DiplomacyDef, EconomyDef, GoodDef, GoodId, GovernanceDef, IdVec, IgId, IndustryPlans,
    InterestGroupDef, LawId, LinkDef, LinkId, LinkModeDef, LinkModeId, LivelihoodDef, MethodDef,
    MethodId, MilitaryDef, NodeDef, NodeId, ProfessionDef, ProfessionId, Rate, Scenario,
    StartBuilding, StartForce, StartPop, StatecraftRules, TechDef, TechId,
};
use serde::Deserialize;

use crate::state::State;
use crate::World;

#[derive(Deserialize)]
pub(super) struct ContentsV14 {
    defs: DefsV14,
    state: State,
}

#[derive(Deserialize)]
struct DefsV14 {
    goods: IdVec<GoodId, GoodDef>,
    buildings: IdVec<BuildingTypeId, BuildingDef>,
    methods: IdVec<MethodId, MethodDef>,
    techs: IdVec<TechId, TechDef>,
    components: IdVec<ComponentId, ComponentDef>,
    link_modes: IdVec<LinkModeId, LinkModeDef>,
    professions: IdVec<ProfessionId, ProfessionDef>,
    interest_groups: IdVec<IgId, InterestGroupDef>,
    scenario: ScenarioV14,
    economy: EconomyDef,
    governance: GovernanceDef,
    military: MilitaryDef,
    diplomacy: DiplomacyDef,
    ai: AiDefV14,
    livelihoods: LivelihoodDef,
    budget: BudgetDef,
    companies: CompaniesDef,
}

#[derive(Deserialize)]
struct ScenarioV14 {
    start: Date,
    player: Option<CountryId>,
    countries: IdVec<CountryId, CountryDefV14>,
    nodes: IdVec<NodeId, NodeDef>,
    links: IdVec<LinkId, LinkDef>,
    buildings: Vec<StartBuilding>,
    pops: Vec<StartPop>,
    forces: Vec<StartForce>,
}

/// Also the shape of versions 11 to 13.
#[derive(Deserialize)]
pub(super) struct CountryDefV14 {
    key: String,
    name: String,
    capital: NodeId,
    treasury: f64,
    techs: Vec<TechId>,
    laws: Vec<LawId>,
    rates: Vec<(Rate, f64)>,
}

#[derive(Deserialize)]
struct AiDefV14 {
    enabled: bool,
    industry: IndustryPlans,
    colonies: ColonialPlans,
    statecraft: StatecraftRules,
    armament: ArmamentRules,
    campaigns: CampaignRules,
    crises: CrisisPlans,
}

impl ContentsV14 {
    /// The campaign goes on with the debts that its countries have by now.
    pub(super) fn migrate(self) -> World {
        World {
            defs: Arc::new(self.defs.migrate()),
            state: self.state,
        }
    }
}

impl DefsV14 {
    fn migrate(self) -> Defs {
        Defs {
            goods: self.goods,
            buildings: self.buildings,
            methods: self.methods,
            techs: self.techs,
            components: self.components,
            link_modes: self.link_modes,
            professions: self.professions,
            interest_groups: self.interest_groups,
            scenario: self.scenario.migrate(),
            economy: self.economy,
            governance: self.governance,
            military: self.military,
            diplomacy: self.diplomacy,
            ai: self.ai.migrate(),
            livelihoods: self.livelihoods,
            budget: self.budget,
            companies: self.companies,
        }
    }
}

impl ScenarioV14 {
    fn migrate(self) -> Scenario {
        Scenario {
            start: self.start,
            player: self.player,
            countries: CountryDefV14::migrate_all(self.countries),
            nodes: self.nodes,
            links: self.links,
            buildings: self.buildings,
            pops: self.pops,
            forces: self.forces,
        }
    }
}

impl CountryDefV14 {
    /// Nobody owed anything on the first day.
    pub(super) fn migrate_all(old: IdVec<CountryId, Self>) -> IdVec<CountryId, CountryDef> {
        let migrate = |old: Self| CountryDef {
            key: old.key,
            name: old.name,
            capital: old.capital,
            treasury: old.treasury,
            techs: old.techs,
            laws: old.laws,
            rates: old.rates,
            debts: Vec::new(),
            weekly: None,
        };
        old.into_iter().map(migrate).collect()
    }
}

impl AiDefV14 {
    fn migrate(self) -> AiDef {
        let standard = AiDef::standard();
        AiDef {
            enabled: self.enabled,
            industry: self.industry,
            colonies: self.colonies,
            statecraft: self.statecraft,
            armament: self.armament,
            campaigns: self.campaigns,
            crises: self.crises,
            reforms: standard.reforms,
            companies: standard.companies,
        }
    }
}
