//! Version 4 (M4): countries without laws, interest groups that nobody asked, one tech at a time,
//! and frontiers that stay frontiers. Types whose shape has not changed since are used as they
//! are; whoever changes one must copy the old shape here first.

use std::collections::BTreeSet;
use std::sync::Arc;

use defs::{
    BuildingDef, BuildingTypeId, ComponentDef, ComponentId, CountryId, Date, Defs, GoodDef, GoodId,
    GovernanceDef, IdVec, IgId, InterestGroupDef, LinkModeDef, LinkModeId, LogEntry, MethodDef,
    MethodId, NodeId, ProfessionDef, ProfessionId, TechId,
};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;

use super::revive;
use super::v10::{EconomyDefV10, MarketV10};
use super::v12::{migrate_techs, TechDefV12};
use super::v5::DefsV5;
use super::v8::{LedgerV8, PopsV8, ProjectV8, ScenarioV8};
use super::v9::GovernanceDefV9;
use crate::state::{
    Buildings, Companies, Countries, Depot, Diplomacy, Forces, Goods, Links, LoggedCommand, Nodes,
    Shipment, State, Traffic,
};
use crate::World;

#[derive(Deserialize)]
pub(super) struct ContentsV4 {
    defs: DefsV4,
    state: StateV4,
}

/// Also the shape of version 3.
#[derive(Deserialize)]
pub(super) struct DefsV4 {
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
}

#[derive(Deserialize)]
struct StateV4 {
    date: Date,
    days_elapsed: u64,
    seed: u64,
    rng: ChaCha8Rng,
    log: Arc<Vec<LogEntry>>,
    commands: Vec<LoggedCommand>,
    countries: CountriesV4,
    nodes: NodesV4,
    links: Links,
    shipments: Vec<Shipment>,
    buildings: Buildings,
    pops: PopsV8,
}

#[derive(Deserialize)]
struct CountriesV4 {
    treasury: IdVec<CountryId, f64>,
    techs: IdVec<CountryId, BTreeSet<TechId>>,
    research: IdVec<CountryId, Option<TechId>>,
    tariffs: IdVec<CountryId, IdVec<CountryId, Goods>>,
    income_tax: IdVec<CountryId, f64>,
    ledger: IdVec<CountryId, LedgerV8>,
}

#[derive(Deserialize)]
struct NodesV4 {
    owner: IdVec<NodeId, Option<CountryId>>,
    market: IdVec<NodeId, MarketV10>,
    harvest: IdVec<NodeId, f64>,
    projects: IdVec<NodeId, Vec<ProjectV8>>,
    projects_queued: u32,
    depot: IdVec<NodeId, Depot>,
    berths: IdVec<NodeId, Traffic>,
}

impl ContentsV4 {
    /// Every country gets the laws of a new campaign and keeps its rates, even one that those
    /// laws would not allow it to set. Research goes on without points, of which there were none.
    pub(super) fn migrate(self) -> World {
        let (defs, old) = (self.defs.migrate(), self.state);
        let mut countries = Countries::new(
            &defs,
            old.countries.treasury,
            old.countries.techs,
            old.countries.research,
        );
        countries.tariffs = old.countries.tariffs;
        for (country, rate) in old
            .countries
            .income_tax
            .ids()
            .zip(&*old.countries.income_tax)
        {
            countries.rates[country].income_tax = *rate;
        }
        let ledgers = old.countries.ledger.into_iter();
        countries.ledger = ledgers.map(|ledger| ledger.migrate().migrate()).collect();
        let nodes = Nodes {
            market: old
                .nodes
                .market
                .into_iter()
                .map(MarketV10::migrate)
                .collect(),
            harvest: old.nodes.harvest,
            projects: ProjectV8::migrate_all(old.nodes.projects),
            projects_queued: old.nodes.projects_queued,
            depot: old.nodes.depot,
            berths: old.nodes.berths,
            ..Nodes::new(&defs, old.nodes.owner)
        };
        let state = State {
            date: old.date,
            days_elapsed: old.days_elapsed,
            seed: old.seed,
            rng: old.rng,
            log: old.log,
            commands: old.commands,
            countries,
            nodes,
            links: old.links,
            shipments: old.shipments.into(),
            buildings: old.buildings,
            pops: old.pops.migrate(),
            forces: Forces::default(),
            diplomacy: Diplomacy::default(),
            companies: Companies::default(),
        };
        revive(defs, state)
    }
}

impl DefsV4 {
    /// The campaign goes on under the built-in governance.
    pub(super) fn migrate(self) -> Defs {
        let defs = DefsV5 {
            governance: GovernanceDefV9::from(GovernanceDef::standard(
                &self.goods,
                &self.professions,
                &self.methods,
                &migrate_techs(self.techs.clone()),
                &self.interest_groups,
            )),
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
        };
        defs.migrate()
    }
}
