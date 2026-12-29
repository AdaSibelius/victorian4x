//! Version 7 (M8a): countries that nobody plays do nothing on their own. Types whose shape has not
//! changed since are used as they are; whoever changes one must copy the old shape here first.

use std::sync::Arc;

use defs::{
    AiDef, BuildingDef, BuildingTypeId, ComponentDef, ComponentId, Defs, DiplomacyDef, EconomyDef,
    GoodDef, GoodId, GovernanceDef, IdVec, IgId, InterestGroupDef, LinkModeDef, LinkModeId,
    MethodDef, MethodId, MilitaryDef, ProfessionDef, ProfessionId, Scenario, TechDef, TechId,
};
use serde::Deserialize;

use crate::state::State;
use crate::World;

#[derive(Deserialize)]
pub(super) struct ContentsV7 {
    defs: DefsV7,
    state: State,
}

#[derive(Deserialize)]
pub(super) struct DefsV7 {
    pub(super) goods: IdVec<GoodId, GoodDef>,
    pub(super) buildings: IdVec<BuildingTypeId, BuildingDef>,
    pub(super) methods: IdVec<MethodId, MethodDef>,
    pub(super) techs: IdVec<TechId, TechDef>,
    pub(super) components: IdVec<ComponentId, ComponentDef>,
    pub(super) link_modes: IdVec<LinkModeId, LinkModeDef>,
    pub(super) professions: IdVec<ProfessionId, ProfessionDef>,
    pub(super) interest_groups: IdVec<IgId, InterestGroupDef>,
    pub(super) scenario: Scenario,
    pub(super) economy: EconomyDef,
    pub(super) governance: GovernanceDef,
    pub(super) military: MilitaryDef,
    pub(super) diplomacy: DiplomacyDef,
}

impl ContentsV7 {
    pub(super) fn migrate(self) -> World {
        World {
            defs: Arc::new(self.defs.migrate()),
            state: self.state,
        }
    }
}

impl DefsV7 {
    /// The other countries wake up and act by the built-in rules.
    pub(super) fn migrate(self) -> Defs {
        Defs {
            ai: AiDef::standard(),
            goods: self.goods,
            buildings: self.buildings,
            methods: self.methods,
            techs: self.techs,
            components: self.components,
            link_modes: self.link_modes,
            professions: self.professions,
            interest_groups: self.interest_groups,
            scenario: self.scenario,
            economy: self.economy,
            governance: self.governance,
            military: self.military,
            diplomacy: self.diplomacy,
        }
    }
}
