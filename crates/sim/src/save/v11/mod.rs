//! Version 11 (#46): businesses that belong to the owners of their node, links that pay their crews
//! everything, and no tax on profits. Types whose shape has not changed since are used as they are;
//! whoever changes one must copy the old shape here first.

mod rules;
mod state;

use std::sync::Arc;

use defs::{
    BuildingDef, BuildingTypeId, CompaniesDef, ComponentDef, ComponentId, Defs, EconomyDef,
    GoodDef, GoodId, GovernanceDef, IdVec, IgId, InterestGroupDef, LinkModeDef, LinkModeId,
    LivelihoodDef, MethodDef, MethodId, MilitaryDef, ProfessionDef, ProfessionId, TechId,
};
use serde::Deserialize;

use super::v12::{migrate_techs, TechDefV12};
use super::v13::{AiDefV13, DiplomacyDefV13, ScenarioV13};
use crate::World;

pub(super) use rules::{add_laws, LawSetV11};
use rules::{BudgetDefV11, GovernanceDefV11};
use state::StateV11;

#[derive(Deserialize)]
pub(super) struct ContentsV11 {
    defs: DefsV11,
    state: StateV11,
}

#[derive(Deserialize)]
struct DefsV11 {
    goods: IdVec<GoodId, GoodDef>,
    buildings: IdVec<BuildingTypeId, BuildingDef>,
    methods: IdVec<MethodId, MethodDef>,
    techs: IdVec<TechId, TechDefV12>,
    components: IdVec<ComponentId, ComponentDef>,
    link_modes: IdVec<LinkModeId, LinkModeDef>,
    professions: IdVec<ProfessionId, ProfessionDef>,
    interest_groups: IdVec<IgId, InterestGroupDef>,
    scenario: ScenarioV13,
    economy: EconomyDef,
    governance: GovernanceDefV11,
    military: MilitaryDef,
    diplomacy: DiplomacyDefV13,
    ai: AiDefV13,
    livelihoods: LivelihoodDef,
    budget: BudgetDefV11,
}

impl ContentsV11 {
    pub(super) fn migrate(self) -> World {
        let defs = self.defs.migrate();
        World {
            state: self.state.migrate(&defs),
            defs: Arc::new(defs),
        }
    }
}

impl DefsV11 {
    /// From now on owners found companies by the built-in rules.
    fn migrate(self) -> Defs {
        let techs = migrate_techs(self.techs);
        let standard = GovernanceDef::standard(
            &self.goods,
            &self.professions,
            &self.methods,
            &techs,
            &self.interest_groups,
        );
        let (goods, buildings) = (&self.goods, &self.buildings);
        let companies = CompaniesDef::standard(goods, buildings, &self.link_modes, &techs);
        Defs {
            companies,
            governance: self.governance.migrate(&standard),
            budget: self.budget.migrate(),
            goods: self.goods,
            buildings: self.buildings,
            methods: self.methods,
            techs,
            components: self.components,
            link_modes: self.link_modes,
            professions: self.professions,
            interest_groups: self.interest_groups,
            scenario: self.scenario.migrate(),
            economy: self.economy,
            military: self.military,
            diplomacy: self.diplomacy.migrate(),
            ai: self.ai.migrate(),
            livelihoods: self.livelihoods,
        }
    }
}
