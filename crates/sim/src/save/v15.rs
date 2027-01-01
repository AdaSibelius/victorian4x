//! Version 15 (#86): countries whose first budget is guessed from their treasury, and rivals that do
//! nothing for companies. Types whose shape has not changed since are used as they are; whoever
//! changes one must copy the old shape here first.

use std::sync::Arc;

use defs::{
    AiDef, ArmamentRules, BudgetDef, BuildingDef, BuildingTypeId, CampaignRules, ColonialPlans,
    CompaniesDef, ComponentDef, ComponentId, CountryDef, CountryId, CrisisPlans, Date, Defs,
    DiplomacyDef, EconomyDef, GoodDef, GoodId, GovernanceDef, IdVec, IgId, IndustryPlans,
    InterestGroupDef, LawId, LinkDef, LinkId, LinkModeDef, LinkModeId, LivelihoodDef, MethodDef,
    MethodId, MilitaryDef, NodeDef, NodeId, ProfessionDef, ProfessionId, Rate, ReformPlans,
    Scenario, StartBuilding, StartForce, StartPop, StatecraftRules, TechDef, TechId,
};
use serde::Deserialize;

use crate::state::State;
use crate::World;

#[derive(Deserialize)]
pub(super) struct ContentsV15 {
    defs: DefsV15,
    state: State,
}

#[derive(Deserialize)]
struct DefsV15 {
    goods: IdVec<GoodId, GoodDef>,
    buildings: IdVec<BuildingTypeId, BuildingDef>,
    methods: IdVec<MethodId, MethodDef>,
    techs: IdVec<TechId, TechDef>,
    components: IdVec<ComponentId, ComponentDef>,
    link_modes: IdVec<LinkModeId, LinkModeDef>,
    professions: IdVec<ProfessionId, ProfessionDef>,
    interest_groups: IdVec<IgId, InterestGroupDef>,
    scenario: ScenarioV15,
    economy: EconomyDef,
    governance: GovernanceDef,
    military: MilitaryDef,
    diplomacy: DiplomacyDef,
    ai: AiDefV15,
    livelihoods: LivelihoodDef,
    budget: BudgetDef,
    companies: CompaniesDef,
}

#[derive(Deserialize)]
struct ScenarioV15 {
    start: Date,
    player: Option<CountryId>,
    countries: IdVec<CountryId, CountryDefV15>,
    nodes: IdVec<NodeId, NodeDef>,
    links: IdVec<LinkId, LinkDef>,
    buildings: Vec<StartBuilding>,
    pops: Vec<StartPop>,
    forces: Vec<StartForce>,
}

#[derive(Deserialize)]
struct CountryDefV15 {
    key: String,
    name: String,
    capital: NodeId,
    treasury: f64,
    techs: Vec<TechId>,
    laws: Vec<LawId>,
    rates: Vec<(Rate, f64)>,
    debts: Vec<(CountryId, f64)>,
}

#[derive(Deserialize)]
struct AiDefV15 {
    enabled: bool,
    industry: IndustryPlans,
    colonies: ColonialPlans,
    statecraft: StatecraftRules,
    armament: ArmamentRules,
    campaigns: CampaignRules,
    crises: CrisisPlans,
    reforms: ReformPlans,
}

impl ContentsV15 {
    /// From now on rivals subsidize companies and sell charters by the built-in rules. What countries
    /// earn and spend by now is in the state.
    pub(super) fn migrate(self) -> World {
        World {
            defs: Arc::new(self.defs.migrate()),
            state: self.state,
        }
    }
}

impl DefsV15 {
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

impl ScenarioV15 {
    fn migrate(self) -> Scenario {
        Scenario {
            start: self.start,
            player: self.player,
            countries: self
                .countries
                .into_iter()
                .map(CountryDefV15::migrate)
                .collect(),
            nodes: self.nodes,
            links: self.links,
            buildings: self.buildings,
            pops: self.pops,
            forces: self.forces,
        }
    }
}

impl CountryDefV15 {
    fn migrate(self) -> CountryDef {
        CountryDef {
            key: self.key,
            name: self.name,
            capital: self.capital,
            treasury: self.treasury,
            techs: self.techs,
            laws: self.laws,
            rates: self.rates,
            debts: self.debts,
            weekly: None,
        }
    }
}

impl AiDefV15 {
    fn migrate(self) -> AiDef {
        AiDef {
            enabled: self.enabled,
            industry: self.industry,
            colonies: self.colonies,
            statecraft: self.statecraft,
            armament: self.armament,
            campaigns: self.campaigns,
            crises: self.crises,
            reforms: self.reforms,
            companies: AiDef::standard().companies,
        }
    }
}
