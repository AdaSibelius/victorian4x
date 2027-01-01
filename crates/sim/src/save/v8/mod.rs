//! Version 8 (M8b): people without a living unless a building hired them, projects that only a state
//! pays for, and a player who always has the first country. Types whose shape has not changed since
//! are used as they are; whoever changes one must copy the old shape here first.

mod state;

use std::sync::Arc;

use defs::{
    AiDef, ArmamentRules, BuildingDef, BuildingTypeId, CampaignRules, ColonialPlans, CompaniesDef,
    ComponentDef, ComponentId, Control, CountryId, Date, Defs, GoodDef, GoodId, IdVec, IgId,
    InterestGroupDef, LinkDef, LinkId, LinkModeDef, LinkModeId, LivelihoodDef, MethodDef, MethodId,
    MilitaryDef, NodeDef, NodeId, ProfessionDef, ProfessionId, Scenario, StartBuilding, TechId,
};
use serde::Deserialize;

use super::v10::{EconomyDefV10, IndustryPlansV10};
use super::v12::{migrate_techs, TechDefV12};
use super::v13::{DiplomacyDefV13, StatecraftRulesV13};
use super::v9::{CountryDefV9, GovernanceDefV9, StartPopV9};
use crate::World;

pub(super) use state::{CountriesV8, LedgerV8, NodesV8, PopsV8, ProjectV8, StateV8};

#[derive(Deserialize)]
pub(super) struct ContentsV8 {
    defs: DefsV8,
    state: StateV8,
}

#[derive(Deserialize)]
struct DefsV8 {
    goods: IdVec<GoodId, GoodDef>,
    buildings: IdVec<BuildingTypeId, BuildingDef>,
    methods: IdVec<MethodId, MethodDef>,
    techs: IdVec<TechId, TechDefV12>,
    components: IdVec<ComponentId, ComponentDef>,
    link_modes: IdVec<LinkModeId, LinkModeDef>,
    professions: IdVec<ProfessionId, ProfessionDef>,
    interest_groups: IdVec<IgId, InterestGroupDef>,
    scenario: ScenarioV8,
    economy: EconomyDefV10,
    governance: GovernanceDefV9,
    military: MilitaryDef,
    diplomacy: DiplomacyDefV13,
    ai: AiDefV8,
}

#[derive(Deserialize)]
struct AiDefV8 {
    enabled: bool,
    industry: IndustryPlansV10,
    colonies: ColonialPlans,
    statecraft: StatecraftRulesV13,
    armament: ArmamentRules,
    campaigns: CampaignRules,
}

/// Also the shape of all versions before.
#[derive(Deserialize)]
pub(super) struct ScenarioV8 {
    start: Date,
    countries: IdVec<CountryId, CountryDefV9>,
    nodes: IdVec<NodeId, NodeDefV8>,
    links: IdVec<LinkId, LinkDef>,
    buildings: Vec<StartBuilding>,
    pops: Vec<StartPopV9>,
}

#[derive(Deserialize)]
struct NodeDefV8 {
    key: String,
    name: String,
    position: (f64, f64),
    control: Control,
}

impl ContentsV8 {
    pub(super) fn migrate(self) -> World {
        let defs = self.defs.migrate();
        World {
            state: self.state.migrate(&defs),
            defs: Arc::new(defs),
        }
    }
}

impl DefsV8 {
    /// From now on people find other livings by the built-in rules, and by the built-in rules of a treasury.
    fn migrate(self) -> Defs {
        let techs = migrate_techs(self.techs);
        let governance = self.governance.migrate(
            &self.goods,
            &self.professions,
            &self.methods,
            &techs,
            &self.interest_groups,
        );
        let standard = AiDef::standard();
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
            livelihoods: LivelihoodDef::standard(&self.professions),
            scenario,
            ai: AiDef {
                enabled: self.ai.enabled,
                industry: self.ai.industry.migrate(),
                colonies: self.ai.colonies,
                statecraft: self.ai.statecraft.migrate(),
                armament: self.ai.armament,
                campaigns: self.ai.campaigns,
                crises: standard.crises,
                reforms: standard.reforms,
                companies: standard.companies,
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
        }
    }
}

impl ScenarioV8 {
    pub(super) fn migrate(self, economy: &EconomyDefV10) -> Scenario {
        let mut people: IdVec<NodeId, f64> = self.nodes.iter().map(|_| 0.0).collect();
        let pops = StartPopV9::migrate_all(self.pops);
        for pop in &pops {
            people[pop.node] += f64::from(pop.size);
        }
        let share = economy.labor.workforce_share * LivelihoodDef::PLOTS_PER_WORKER;
        let nodes = self.nodes.into_iter().zip(people);
        Scenario {
            start: self.start,
            player: self.countries.ids().next(),
            nodes: nodes
                .map(|(node, people)| NodeDef {
                    key: node.key,
                    name: node.name,
                    position: node.position,
                    control: node.control,
                    plots: (people * share) as u32,
                })
                .collect(),
            countries: CountryDefV9::migrate_all(self.countries),
            links: self.links,
            buildings: self.buildings,
            pops,
            forces: Vec::new(),
        }
    }
}
