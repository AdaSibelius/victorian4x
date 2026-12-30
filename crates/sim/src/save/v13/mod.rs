//! Version 13 (#18): countries that start without forces, plays in which only one side makes demands,
//! and offers that rivals repeat. Types whose shape has not changed since are used as they are;
//! whoever changes one must copy the old shape here first.

mod rules;
mod state;

use std::sync::Arc;

use defs::{
    BudgetDef, BuildingDef, BuildingTypeId, CompaniesDef, ComponentDef, ComponentId, Defs,
    EconomyDef, GoodDef, GoodId, GovernanceDef, IdVec, IgId, InterestGroupDef, LinkModeDef,
    LinkModeId, LivelihoodDef, MethodDef, MethodId, MilitaryDef, ProfessionDef, ProfessionId,
    TechDef, TechId,
};
use serde::Deserialize;

use crate::World;

pub(super) use rules::{AiDefV13, DiplomacyDefV13, ScenarioV13, StatecraftRulesV13};
pub(super) use state::{DiplomacyV13, StateV13};

#[derive(Deserialize)]
pub(super) struct ContentsV13 {
    defs: DefsV13,
    state: StateV13,
}

#[derive(Deserialize)]
struct DefsV13 {
    goods: IdVec<GoodId, GoodDef>,
    buildings: IdVec<BuildingTypeId, BuildingDef>,
    methods: IdVec<MethodId, MethodDef>,
    techs: IdVec<TechId, TechDef>,
    components: IdVec<ComponentId, ComponentDef>,
    link_modes: IdVec<LinkModeId, LinkModeDef>,
    professions: IdVec<ProfessionId, ProfessionDef>,
    interest_groups: IdVec<IgId, InterestGroupDef>,
    scenario: ScenarioV13,
    economy: EconomyDef,
    governance: GovernanceDef,
    military: MilitaryDef,
    diplomacy: DiplomacyDefV13,
    ai: AiDefV13,
    livelihoods: LivelihoodDef,
    budget: BudgetDef,
    companies: CompaniesDef,
}

impl ContentsV13 {
    /// The campaign goes on with the built-in rules of crises.
    pub(super) fn migrate(self) -> World {
        let defs = Defs {
            goods: self.defs.goods,
            buildings: self.defs.buildings,
            methods: self.defs.methods,
            techs: self.defs.techs,
            components: self.defs.components,
            link_modes: self.defs.link_modes,
            professions: self.defs.professions,
            interest_groups: self.defs.interest_groups,
            scenario: self.defs.scenario.migrate(),
            economy: self.defs.economy,
            governance: self.defs.governance,
            military: self.defs.military,
            diplomacy: self.defs.diplomacy.migrate(),
            ai: self.defs.ai.migrate(),
            livelihoods: self.defs.livelihoods,
            budget: self.defs.budget,
            companies: self.defs.companies,
        };
        World {
            defs: Arc::new(defs),
            state: self.state.migrate(),
        }
    }
}
