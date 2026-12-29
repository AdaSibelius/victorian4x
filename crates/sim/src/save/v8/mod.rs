//! Version 8 (M8b): people without a living unless a building hired them, projects that only a state
//! pays for, and a player who always has the first country. Types whose shape has not changed since
//! are used as they are; whoever changes one must copy the old shape here first.

mod state;

use std::sync::Arc;

use defs::{
    AiDef, ArmamentRules, BuildingDef, BuildingTypeId, CampaignRules, ColonialPlans, ComponentDef,
    ComponentId, Control, CountryDef, CountryId, Date, Defs, DiplomacyDef, EconomyDef, GoodDef,
    GoodId, GovernanceDef, IdVec, IgId, IndustryPlans, InterestGroupDef, LinkDef, LinkId,
    LinkModeDef, LinkModeId, LivelihoodDef, MethodDef, MethodId, MilitaryDef, NodeDef, NodeId,
    ProfessionDef, ProfessionId, Scenario, StartBuilding, StartPop, StatecraftRules, TechDef,
    TechId,
};
use serde::Deserialize;

use crate::World;

pub(super) use state::{widen, CountriesV8, LedgerV8, NodesV8, PopsV8, ProjectV8, StateV8};

/// Of the workers of a node on the first day, how many get a plot there. No older scenario says.
const PLOTS_PER_WORKER: f64 = 0.5;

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
    techs: IdVec<TechId, TechDef>,
    components: IdVec<ComponentId, ComponentDef>,
    link_modes: IdVec<LinkModeId, LinkModeDef>,
    professions: IdVec<ProfessionId, ProfessionDef>,
    interest_groups: IdVec<IgId, InterestGroupDef>,
    scenario: ScenarioV8,
    economy: EconomyDef,
    governance: GovernanceDef,
    military: MilitaryDef,
    diplomacy: DiplomacyDef,
    ai: AiDefV8,
}

#[derive(Deserialize)]
struct AiDefV8 {
    enabled: bool,
    industry: IndustryPlans,
    colonies: ColonialPlans,
    statecraft: StatecraftRules,
    armament: ArmamentRules,
    campaigns: CampaignRules,
}

/// Also the shape of all versions before.
#[derive(Deserialize)]
pub(super) struct ScenarioV8 {
    start: Date,
    countries: IdVec<CountryId, CountryDef>,
    nodes: IdVec<NodeId, NodeDefV8>,
    links: IdVec<LinkId, LinkDef>,
    buildings: Vec<StartBuilding>,
    pops: Vec<StartPop>,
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
        World {
            defs: Arc::new(self.defs.migrate()),
            state: self.state.migrate(),
        }
    }
}

impl DefsV8 {
    /// From now on people find other livings by the built-in rules, and rivals adjust their tax.
    fn migrate(self) -> Defs {
        Defs {
            livelihoods: LivelihoodDef::standard(&self.professions),
            scenario: self.scenario.migrate(&self.economy),
            ai: AiDef {
                budget: AiDef::standard().budget,
                enabled: self.ai.enabled,
                industry: self.ai.industry,
                colonies: self.ai.colonies,
                statecraft: self.ai.statecraft,
                armament: self.ai.armament,
                campaigns: self.ai.campaigns,
            },
            goods: self.goods,
            buildings: self.buildings,
            methods: self.methods,
            techs: self.techs,
            components: self.components,
            link_modes: self.link_modes,
            professions: self.professions,
            interest_groups: self.interest_groups,
            economy: self.economy,
            governance: self.governance,
            military: self.military,
            diplomacy: self.diplomacy,
        }
    }
}

impl ScenarioV8 {
    pub(super) fn migrate(self, economy: &EconomyDef) -> Scenario {
        let mut people: IdVec<NodeId, f64> = self.nodes.iter().map(|_| 0.0).collect();
        for pop in &self.pops {
            people[pop.node] += f64::from(pop.size);
        }
        let share = economy.labor.workforce_share * PLOTS_PER_WORKER;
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
            countries: self.countries,
            links: self.links,
            buildings: self.buildings,
            pops: self.pops,
        }
    }
}
