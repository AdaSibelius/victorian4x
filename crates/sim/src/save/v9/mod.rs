//! Version 9 (#41): links that pay everyone at their ends, projects that build themselves, and no
//! laws about land and labor. Types whose shape has not changed since are used as they are; whoever
//! changes one must copy the old shape here first.

mod rules;
mod state;

use std::sync::Arc;

use defs::{
    BuildingDef, BuildingTypeId, CompaniesDef, ComponentDef, ComponentId, CountryDef, CountryId,
    Date, Defs, GoodDef, GoodId, IdVec, IgId, InterestGroupDef, LinkDef, LinkId, LinkModeDef,
    LinkModeId, MethodDef, MethodId, MilitaryDef, NodeDef, NodeId, ProfessionDef, ProfessionId,
    Scenario, StartBuilding, StartPop, TechId,
};
use serde::Deserialize;

use super::v10::{AiDefV10, EconomyDefV10};
use super::v12::{migrate_techs, TechDefV12};
use super::v13::DiplomacyDefV13;
use crate::World;

use rules::LivelihoodDefV9;
pub(super) use rules::{GovernanceDefV9, LawSetV9};
use state::StateV9;

#[derive(Deserialize)]
pub(super) struct ContentsV9 {
    defs: DefsV9,
    state: StateV9,
}

#[derive(Deserialize)]
struct DefsV9 {
    goods: IdVec<GoodId, GoodDef>,
    buildings: IdVec<BuildingTypeId, BuildingDef>,
    methods: IdVec<MethodId, MethodDef>,
    techs: IdVec<TechId, TechDefV12>,
    components: IdVec<ComponentId, ComponentDef>,
    link_modes: IdVec<LinkModeId, LinkModeDef>,
    professions: IdVec<ProfessionId, ProfessionDef>,
    interest_groups: IdVec<IgId, InterestGroupDef>,
    scenario: ScenarioV9,
    economy: EconomyDefV10,
    governance: GovernanceDefV9,
    military: MilitaryDef,
    diplomacy: DiplomacyDefV13,
    ai: AiDefV10,
    livelihoods: LivelihoodDefV9,
}

#[derive(Deserialize)]
struct ScenarioV9 {
    start: Date,
    player: Option<CountryId>,
    countries: IdVec<CountryId, CountryDefV9>,
    nodes: IdVec<NodeId, NodeDef>,
    links: IdVec<LinkId, LinkDef>,
    buildings: Vec<StartBuilding>,
    pops: Vec<StartPopV9>,
}

/// Also the shape of all versions before.
#[derive(Deserialize)]
pub(super) struct CountryDefV9 {
    key: String,
    name: String,
    capital: NodeId,
    treasury: f64,
    techs: Vec<TechId>,
}

/// Also the shape of all versions before.
#[derive(Deserialize)]
pub(super) struct StartPopV9 {
    node: NodeId,
    profession: ProfessionId,
    size: u32,
}

impl ContentsV9 {
    pub(super) fn migrate(self) -> World {
        let defs = self.defs.migrate();
        World {
            state: self.state.migrate(&defs),
            defs: Arc::new(defs),
        }
    }
}

impl DefsV9 {
    /// From now on links and building sites hire people by the built-in rules. Everyone is free and
    /// owes no rent, as before.
    fn migrate(self) -> Defs {
        let techs = migrate_techs(self.techs);
        let governance = self.governance.migrate(
            &self.goods,
            &self.professions,
            &self.methods,
            &techs,
            &self.interest_groups,
        );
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
            livelihoods: self.livelihoods.migrate(&self.professions),
            scenario: Scenario {
                start: self.scenario.start,
                player: self.scenario.player,
                countries: CountryDefV9::migrate_all(self.scenario.countries),
                nodes: self.scenario.nodes,
                links: self.scenario.links,
                buildings: self.scenario.buildings,
                pops: StartPopV9::migrate_all(self.scenario.pops),
                forces: Vec::new(),
            },
            goods: self.goods,
            buildings: self.buildings,
            methods: self.methods,
            techs,
            components: self.components,
            link_modes: self.link_modes,
            professions: self.professions,
            interest_groups: self.interest_groups,
            military: self.military,
            diplomacy: self.diplomacy.migrate(),
            ai: self.ai.migrate(),
        }
    }
}

impl CountryDefV9 {
    pub(super) fn migrate_all(old: IdVec<CountryId, Self>) -> IdVec<CountryId, CountryDef> {
        let migrate = |old: Self| CountryDef {
            key: old.key,
            name: old.name,
            capital: old.capital,
            treasury: old.treasury,
            techs: old.techs,
            laws: Vec::new(),
            rates: Vec::new(),
            debts: Vec::new(),
            weekly: None,
        };
        old.into_iter().map(migrate).collect()
    }
}

impl StartPopV9 {
    pub(super) fn migrate_all(old: Vec<Self>) -> Vec<StartPop> {
        let migrate = |old: Self| StartPop {
            node: old.node,
            profession: old.profession,
            size: old.size,
            enslaved: false,
        };
        old.into_iter().map(migrate).collect()
    }
}
