//! Version 10 (#45): an income tax as the only tax, states that go into debt without anybody lending
//! to them, and prices that nothing moves for good. Types whose shape has not changed since are used
//! as they are; whoever changes one must copy the old shape here first.

mod people;
mod rules;
mod state;

use std::sync::Arc;

use defs::{
    BuildingDef, BuildingTypeId, CompaniesDef, ComponentDef, ComponentId, CountryDef, CountryId,
    Date, Defs, GoodDef, GoodId, IdVec, IgId, InterestGroupDef, LawId, LinkDef, LinkId,
    LinkModeDef, LinkModeId, LivelihoodDef, MethodDef, MethodId, MilitaryDef, NodeDef, NodeId,
    ProfessionDef, ProfessionId, Scenario, StartBuilding, StartPop, TechId,
};
use serde::Deserialize;

use super::v12::{migrate_techs, TechDefV12};
use super::v13::DiplomacyDefV13;
use crate::World;

use rules::GovernanceDefV10;
pub(super) use rules::{AiDefV10, EconomyDefV10, IndustryPlansV10, StateRulesV10};
use state::StateV10;
pub(super) use state::{
    take_over_budgets, widen, CountriesV10, LedgerV10, MarketV10, NodesV10, StandingV10,
};

#[derive(Deserialize)]
pub(super) struct ContentsV10 {
    defs: DefsV10,
    state: StateV10,
}

#[derive(Deserialize)]
struct DefsV10 {
    goods: IdVec<GoodId, GoodDef>,
    buildings: IdVec<BuildingTypeId, BuildingDef>,
    methods: IdVec<MethodId, MethodDef>,
    techs: IdVec<TechId, TechDefV12>,
    components: IdVec<ComponentId, ComponentDef>,
    link_modes: IdVec<LinkModeId, LinkModeDef>,
    professions: IdVec<ProfessionId, ProfessionDef>,
    interest_groups: IdVec<IgId, InterestGroupDef>,
    scenario: ScenarioV10,
    economy: EconomyDefV10,
    governance: GovernanceDefV10,
    military: MilitaryDef,
    diplomacy: DiplomacyDefV13,
    ai: AiDefV10,
    livelihoods: LivelihoodDef,
}

#[derive(Deserialize)]
struct ScenarioV10 {
    start: Date,
    player: Option<CountryId>,
    countries: IdVec<CountryId, CountryDefV10>,
    nodes: IdVec<NodeId, NodeDef>,
    links: IdVec<LinkId, LinkDef>,
    buildings: Vec<StartBuilding>,
    pops: Vec<StartPop>,
}

#[derive(Deserialize)]
struct CountryDefV10 {
    key: String,
    name: String,
    capital: NodeId,
    treasury: f64,
    techs: Vec<TechId>,
    laws: Vec<LawId>,
}

impl ContentsV10 {
    pub(super) fn migrate(self) -> World {
        let defs = self.defs.migrate();
        World {
            state: self.state.migrate(&defs),
            defs: Arc::new(defs),
        }
    }
}

impl DefsV10 {
    /// The campaign goes on with the built-in rules about budgets and banks.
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
        let countries = self.scenario.countries.into_iter();
        let countries = countries.map(|old| CountryDef {
            key: old.key,
            name: old.name,
            capital: old.capital,
            treasury: old.treasury,
            techs: old.techs,
            laws: old.laws,
            rates: Vec::new(),
            debts: Vec::new(),
            weekly: None,
        });
        Defs {
            companies: CompaniesDef::standard(
                &self.goods,
                &self.buildings,
                &self.link_modes,
                &techs,
            ),
            governance,
            economy,
            budget,
            ai: self.ai.migrate(),
            scenario: Scenario {
                start: self.scenario.start,
                player: self.scenario.player,
                countries: countries.collect(),
                nodes: self.scenario.nodes,
                links: self.scenario.links,
                buildings: self.scenario.buildings,
                pops: self.scenario.pops,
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
            livelihoods: self.livelihoods,
        }
    }
}
