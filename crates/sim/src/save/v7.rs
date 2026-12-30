//! Version 7 (M8a): countries that nobody plays do nothing on their own. Types whose shape has not
//! changed since are used as they are; whoever changes one must copy the old shape here first.

use std::sync::Arc;

use defs::{
    AiDef, BuildingDef, BuildingTypeId, CompaniesDef, ComponentDef, ComponentId, Defs, GoodDef,
    GoodId, IdVec, IgId, InterestGroupDef, LinkModeDef, LinkModeId, LivelihoodDef, MethodDef,
    MethodId, MilitaryDef, ProfessionDef, ProfessionId, TechId,
};
use serde::Deserialize;

use super::v10::EconomyDefV10;
use super::v12::{migrate_techs, TechDefV12};
use super::v13::DiplomacyDefV13;
use super::v8::{ScenarioV8, StateV8};
use super::v9::GovernanceDefV9;
use crate::World;

#[derive(Deserialize)]
pub(super) struct ContentsV7 {
    defs: DefsV7,
    state: StateV8,
}

#[derive(Deserialize)]
pub(super) struct DefsV7 {
    pub(super) goods: IdVec<GoodId, GoodDef>,
    pub(super) buildings: IdVec<BuildingTypeId, BuildingDef>,
    pub(super) methods: IdVec<MethodId, MethodDef>,
    pub(super) techs: IdVec<TechId, TechDefV12>,
    pub(super) components: IdVec<ComponentId, ComponentDef>,
    pub(super) link_modes: IdVec<LinkModeId, LinkModeDef>,
    pub(super) professions: IdVec<ProfessionId, ProfessionDef>,
    pub(super) interest_groups: IdVec<IgId, InterestGroupDef>,
    pub(super) scenario: ScenarioV8,
    pub(super) economy: EconomyDefV10,
    pub(super) governance: GovernanceDefV9,
    pub(super) military: MilitaryDef,
    pub(super) diplomacy: DiplomacyDefV13,
}

impl ContentsV7 {
    pub(super) fn migrate(self) -> World {
        let defs = self.defs.migrate();
        World {
            state: self.state.migrate(&defs),
            defs: Arc::new(defs),
        }
    }
}

impl DefsV7 {
    /// The other countries wake up and act by the built-in rules.
    pub(super) fn migrate(self) -> Defs {
        let techs = migrate_techs(self.techs);
        let governance = self.governance.migrate(
            &self.goods,
            &self.professions,
            &self.methods,
            &techs,
            &self.interest_groups,
        );
        let scenario = self.scenario.migrate(&self.economy);
        let (economy, budget) = self.economy.migrate();
        Defs {
            companies: CompaniesDef::standard(
                &self.goods,
                &self.buildings,
                &self.link_modes,
                &techs,
            ),
            economy,
            budget,
            governance,
            ai: AiDef::standard(),
            livelihoods: LivelihoodDef::standard(&self.professions),
            goods: self.goods,
            buildings: self.buildings,
            methods: self.methods,
            techs,
            components: self.components,
            link_modes: self.link_modes,
            professions: self.professions,
            interest_groups: self.interest_groups,
            scenario,
            military: self.military,
            diplomacy: self.diplomacy.migrate(),
        }
    }
}
