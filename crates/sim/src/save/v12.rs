//! Version 12 (#47): technologies have no `era` field yet.

use std::sync::Arc;

use defs::{
    AiDef, BudgetDef, BuildingDef, BuildingTypeId, CompaniesDef, ComponentDef, ComponentId, Defs,
    DiplomacyDef, EconomyDef, GoodDef, GoodId, GovernanceDef, IdVec, IgId, InterestGroupDef,
    LinkModeDef, LinkModeId, LivelihoodDef, MethodDef, MethodId, MilitaryDef, ProfessionDef,
    ProfessionId, Scenario, TechBranch, TechDef, TechId,
};
use serde::Deserialize;

use crate::state::State;
use crate::World;

#[derive(Deserialize)]
pub(super) struct ContentsV12 {
    defs: DefsV12,
    state: State,
}

#[derive(Clone, Deserialize)]
pub(super) struct TechDefV12 {
    key: String,
    name: String,
    branch: TechBranch,
    cost: f64,
    requires: Vec<TechId>,
}

impl TechDefV12 {
    fn migrate(self) -> TechDef {
        TechDef {
            key: self.key,
            name: self.name,
            branch: self.branch,
            era: 1,
            cost: self.cost,
            requires: self.requires,
        }
    }
}

pub(super) fn migrate_techs(old: IdVec<TechId, TechDefV12>) -> IdVec<TechId, TechDef> {
    old.into_iter().map(TechDefV12::migrate).collect()
}

#[derive(Deserialize)]
struct DefsV12 {
    goods: IdVec<GoodId, GoodDef>,
    buildings: IdVec<BuildingTypeId, BuildingDef>,
    methods: IdVec<MethodId, MethodDef>,
    techs: IdVec<TechId, TechDefV12>,
    components: IdVec<ComponentId, ComponentDef>,
    link_modes: IdVec<LinkModeId, LinkModeDef>,
    professions: IdVec<ProfessionId, ProfessionDef>,
    interest_groups: IdVec<IgId, InterestGroupDef>,
    scenario: Scenario,
    economy: EconomyDef,
    governance: GovernanceDef,
    military: MilitaryDef,
    diplomacy: DiplomacyDef,
    ai: AiDef,
    livelihoods: LivelihoodDef,
    budget: BudgetDef,
    companies: CompaniesDef,
}

impl ContentsV12 {
    pub(super) fn migrate(self) -> World {
        let defs = Defs {
            goods: self.defs.goods,
            buildings: self.defs.buildings,
            methods: self.defs.methods,
            techs: migrate_techs(self.defs.techs),
            components: self.defs.components,
            link_modes: self.defs.link_modes,
            professions: self.defs.professions,
            interest_groups: self.defs.interest_groups,
            scenario: self.defs.scenario,
            economy: self.defs.economy,
            governance: self.defs.governance,
            military: self.defs.military,
            diplomacy: self.defs.diplomacy,
            ai: self.defs.ai,
            livelihoods: self.defs.livelihoods,
            budget: self.defs.budget,
            companies: self.defs.companies,
        };
        World {
            defs: Arc::new(defs),
            state: self.state,
        }
    }
}
