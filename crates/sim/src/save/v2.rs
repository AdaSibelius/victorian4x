//! Version 2 (M2): an economy without freight. Types whose shape has not changed since are used
//! as they are; whoever changes one must copy the old shape here first.

use std::collections::BTreeSet;
use std::sync::Arc;

use defs::{
    BuildingDef, BuildingTypeId, ComponentDef, ComponentId, CountryId, Date, Defs, GoodDef, GoodId,
    HarvestRules, IdVec, IgId, IndustryRules, InterestGroupDef, LaborRules, LinkId, LinkModeDef,
    LinkModeId, LogEntry, MarketRules, MethodDef, MethodId, NodeId, PopulationRules, ProfessionDef,
    ProfessionId, TechId, Work,
};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;

use super::revive;
use super::v10::{EconomyDefV10, StateRulesV10};
use super::v12::TechDefV12;
use super::v3::{MarketV3, PopsV3};
use super::v4::DefsV4;
use super::v8::ScenarioV8;
use crate::state::{
    Buildings, Companies, Countries, Diplomacy, Forces, Goods, Ledger, Links, LoggedCommand, Nodes,
    Shipments, State,
};
use crate::World;

#[derive(Deserialize)]
pub(super) struct ContentsV2 {
    defs: DefsV2,
    state: StateV2,
}

#[derive(Deserialize)]
struct DefsV2 {
    goods: IdVec<GoodId, GoodDef>,
    buildings: IdVec<BuildingTypeId, BuildingDef>,
    methods: IdVec<MethodId, MethodDef>,
    techs: IdVec<TechId, TechDefV12>,
    components: IdVec<ComponentId, ComponentDef>,
    link_modes: IdVec<LinkModeId, LinkModeDef>,
    professions: IdVec<ProfessionId, ProfessionDef>,
    interest_groups: IdVec<IgId, InterestGroupDef>,
    scenario: ScenarioV8,
    economy: EconomyV2,
}

#[derive(Deserialize)]
struct EconomyV2 {
    market: MarketRules,
    industry: IndustryRules,
    labor: LaborRules,
    population: PopulationRules,
    state: StateRulesV10,
    harvest: HarvestRules,
}

#[derive(Deserialize)]
struct StateV2 {
    date: Date,
    days_elapsed: u64,
    seed: u64,
    rng: ChaCha8Rng,
    log: Arc<Vec<LogEntry>>,
    commands: Vec<LoggedCommand>,
    countries: CountriesV2,
    nodes: NodesV2,
    links: LinksV2,
    buildings: Buildings,
    pops: PopsV3,
}

#[derive(Deserialize)]
struct CountriesV2 {
    treasury: IdVec<CountryId, f64>,
    techs: IdVec<CountryId, BTreeSet<TechId>>,
    research: IdVec<CountryId, Option<TechId>>,
    ledger: IdVec<CountryId, LedgerV2>,
}

/// Before tariffs were posted.
#[derive(Deserialize)]
struct LedgerV2 {
    opening: f64,
    posted: [f64; 5],
}

#[derive(Deserialize)]
struct NodesV2 {
    owner: IdVec<NodeId, Option<CountryId>>,
    market: IdVec<NodeId, MarketV3>,
    harvest: IdVec<NodeId, f64>,
    projects: IdVec<NodeId, Vec<ProjectV2>>,
}

#[derive(Deserialize)]
struct ProjectV2 {
    building_type: BuildingTypeId,
    method: MethodId,
    delivered: Goods,
    days_worked: u32,
}

/// Also the shape of version 1.
#[derive(Deserialize)]
pub(super) struct LinksV2 {
    pub(super) level: IdVec<LinkId, u32>,
}

impl ContentsV2 {
    /// Freight starts on the day the save was made, with nothing on its way and the tariffs of
    /// a new campaign.
    pub(super) fn migrate(self) -> World {
        let defs = self.defs.migrate();
        let old = self.state;
        let mut countries = Countries::new(
            &defs,
            old.countries.treasury,
            old.countries.techs,
            old.countries.research,
        );
        countries.ledger = old.countries.ledger.iter().map(LedgerV2::migrate).collect();
        let mut nodes = Nodes::new(&defs, old.nodes.owner);
        nodes.market = old.nodes.market.iter().map(MarketV3::migrate).collect();
        nodes.harvest = old.nodes.harvest;
        let queues = old.nodes.projects.iter();
        let queues = queues.map(|queue| queue.iter().map(ProjectV2::migrate).collect());
        nodes.restore_projects(queues.collect());
        let state = State {
            date: old.date,
            days_elapsed: old.days_elapsed,
            seed: old.seed,
            rng: old.rng,
            log: old.log,
            commands: old.commands,
            countries,
            nodes,
            links: Links::new(old.links.level),
            shipments: Shipments::default(),
            buildings: old.buildings,
            pops: old.pops.migrate(),
            forces: Forces::default(),
            diplomacy: Diplomacy::default(),
            companies: Companies::default(),
        };
        revive(defs, state)
    }
}

impl DefsV2 {
    fn migrate(self) -> Defs {
        let standard = EconomyDefV10::standard(&self.goods, &self.professions, &self.buildings);
        let defs = DefsV4 {
            economy: EconomyDefV10 {
                market: self.economy.market,
                industry: self.economy.industry,
                labor: self.economy.labor,
                population: self.economy.population,
                state: self.economy.state,
                harvest: self.economy.harvest,
                freight: standard.freight,
            },
            goods: self.goods,
            buildings: self.buildings,
            methods: self.methods,
            techs: self.techs,
            components: self.components,
            link_modes: self.link_modes,
            professions: self.professions,
            interest_groups: self.interest_groups,
            scenario: self.scenario,
        };
        defs.migrate()
    }
}

impl LedgerV2 {
    fn migrate(&self) -> Ledger {
        let mut ledger = Ledger::opening(self.opening);
        ledger.posted[..self.posted.len()].copy_from_slice(&self.posted);
        ledger
    }
}

impl ProjectV2 {
    fn migrate(&self) -> (Work, Goods, u32) {
        let work = Work::Building {
            building_type: self.building_type,
            method: self.method,
        };
        (work, self.delivered.clone(), self.days_worked)
    }
}
