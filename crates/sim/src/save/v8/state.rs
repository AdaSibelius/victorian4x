//! The state of version 8, and the parts of it that older versions share.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use defs::{
    CountryId, Date, Defs, IdVec, IgId, LogEntry, NodeId, PopId, Posting, ProfessionId, ProjectId,
    TechId, Work,
};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;

use crate::save::v10::{widen, CountriesV10, LedgerV10, MarketV10, NodesV10, StandingV10};
use crate::save::v13::DiplomacyV13;
use crate::save::v9::LawSetV9;
use crate::state::{
    Buildings, Census, Colony, Companies, Countries, Depot, Forces, Goods, Links, Livings,
    LoggedCommand, Nodes, Pops, Project, Research, Savings, Shipments, Source, State, Traffic,
    Unpaid,
};

/// Also the shape of version 7.
#[derive(Deserialize)]
pub(in crate::save) struct StateV8 {
    date: Date,
    days_elapsed: u64,
    seed: u64,
    rng: ChaCha8Rng,
    log: Arc<Vec<LogEntry>>,
    commands: Vec<LoggedCommand>,
    countries: CountriesV8,
    nodes: NodesV8,
    links: Links,
    shipments: Shipments,
    buildings: Buildings,
    pops: PopsV8,
    forces: Forces,
    diplomacy: DiplomacyV13,
}

/// Also the shape of versions 5 to 7.
#[derive(Deserialize)]
pub(in crate::save) struct CountriesV8 {
    treasury: IdVec<CountryId, f64>,
    techs: IdVec<CountryId, BTreeSet<TechId>>,
    research: IdVec<CountryId, Research>,
    laws: IdVec<CountryId, LawSetV9>,
    standing: IdVec<CountryId, IdVec<IgId, StandingV10>>,
    tariffs: IdVec<CountryId, IdVec<CountryId, Goods>>,
    income_tax: IdVec<CountryId, f64>,
    ledger: IdVec<CountryId, LedgerV8>,
}

/// Also the shape of versions 4 to 7.
#[derive(Deserialize)]
pub(in crate::save) struct LedgerV8 {
    opening: f64,
    posted: [f64; 6],
    sources: BTreeMap<(Posting, Source), f64>,
}

/// Also the shape of versions 5 to 7.
#[derive(Deserialize)]
pub(in crate::save) struct NodesV8 {
    owner: IdVec<NodeId, Option<CountryId>>,
    market: IdVec<NodeId, MarketV10>,
    harvest: IdVec<NodeId, f64>,
    projects: IdVec<NodeId, Vec<ProjectV8>>,
    projects_queued: u32,
    depot: IdVec<NodeId, Depot>,
    berths: IdVec<NodeId, Traffic>,
    colony: IdVec<NodeId, Option<Colony>>,
}

/// Also the shape of versions 4 to 7.
#[derive(Deserialize)]
pub(in crate::save) struct ProjectV8 {
    id: ProjectId,
    work: Work,
    delivered: Goods,
    days_worked: u32,
}

/// Also the shape of versions 4 to 7.
#[derive(Deserialize)]
pub(in crate::save) struct PopsV8 {
    node: IdVec<PopId, NodeId>,
    profession: IdVec<PopId, ProfessionId>,
    size: IdVec<PopId, f64>,
    wealth: IdVec<PopId, f64>,
    wage: IdVec<PopId, f64>,
    previous_wage: IdVec<PopId, f64>,
    labor_scarcity: IdVec<PopId, f64>,
    jobs: IdVec<PopId, f64>,
    employed: IdVec<PopId, f64>,
    basic: IdVec<PopId, Vec<f64>>,
    luxury: IdVec<PopId, Vec<f64>>,
    savings: IdVec<PopId, SavingsV8>,
    census: IdVec<PopId, CensusV8>,
}

#[derive(Deserialize)]
struct SavingsV8 {
    opening: f64,
    wages: f64,
    dividends: f64,
    freight: f64,
    tax: f64,
    basic_needs: f64,
    luxuries: f64,
    moved: f64,
}

#[derive(Deserialize)]
struct CensusV8 {
    before: f64,
    moved: f64,
    births: f64,
    deaths: f64,
    hunger_deaths: f64,
}

impl StateV8 {
    pub(in crate::save) fn migrate(self, defs: &Defs) -> State {
        State {
            date: self.date,
            days_elapsed: self.days_elapsed,
            seed: self.seed,
            rng: self.rng,
            log: self.log,
            commands: self.commands,
            countries: self.countries.migrate(defs),
            nodes: self.nodes.migrate(defs),
            links: self.links,
            shipments: self.shipments,
            buildings: self.buildings,
            pops: self.pops.migrate(),
            forces: self.forces,
            diplomacy: self.diplomacy.migrate(),
            companies: Companies::default(),
        }
    }
}

impl CountriesV8 {
    pub(in crate::save) fn migrate(self, defs: &Defs) -> Countries {
        let countries = CountriesV10 {
            treasury: self.treasury,
            techs: self.techs,
            research: self.research,
            laws: LawSetV9::migrate_all(self.laws, defs),
            standing: self.standing,
            tariffs: self.tariffs,
            income_tax: self.income_tax,
            ledger: self.ledger.into_iter().map(LedgerV8::migrate).collect(),
        };
        countries.migrate(defs)
    }
}

impl LedgerV8 {
    pub(in crate::save) fn migrate(self) -> LedgerV10 {
        LedgerV10 {
            opening: self.opening,
            posted: widen(&self.posted),
            sources: self.sources,
        }
    }
}

impl NodesV8 {
    pub(in crate::save) fn migrate(self, defs: &Defs) -> Nodes {
        let nodes = NodesV10 {
            owner: self.owner,
            market: self.market,
            harvest: self.harvest,
            projects: ProjectV8::migrate_all(self.projects),
            projects_queued: self.projects_queued,
            depot: self.depot,
            berths: self.berths,
            colony: self.colony,
        };
        nodes.migrate(defs)
    }
}

impl ProjectV8 {
    pub(in crate::save) fn migrate_all(
        queues: IdVec<NodeId, Vec<Self>>,
    ) -> IdVec<NodeId, Vec<Project>> {
        let migrate = |old: Self| Project {
            id: old.id,
            work: old.work,
            delivered: old.delivered,
            days_worked: old.days_worked,
            days_paid: 0.0,
            purse: None,
        };
        let queues = queues.into_iter();
        queues
            .map(|queue| queue.into_iter().map(migrate).collect())
            .collect()
    }
}

impl PopsV8 {
    pub(in crate::save) fn migrate(self) -> Pops {
        let savings = self.savings.into_iter().map(|old| Savings {
            opening: old.opening,
            wages: old.wages,
            dividends: old.dividends,
            freight: old.freight,
            tax: old.tax,
            basic_needs: old.basic_needs,
            luxuries: old.luxuries,
            moved: old.moved,
            ..Savings::default()
        });
        let census = self.census.into_iter().map(|old| Census {
            before: old.before,
            moved: old.moved,
            births: old.births,
            deaths: old.deaths,
            hunger_deaths: old.hunger_deaths,
            ..Census::default()
        });
        Pops {
            savings: savings.collect(),
            census: census.collect(),
            livings: self.node.iter().map(|_| Livings::default()).collect(),
            enslaved: self.node.iter().map(|_| false).collect(),
            unpaid: self.node.iter().map(|_| Unpaid::default()).collect(),
            node: self.node,
            profession: self.profession,
            size: self.size,
            wealth: self.wealth,
            wage: self.wage,
            previous_wage: self.previous_wage,
            labor_scarcity: self.labor_scarcity,
            jobs: self.jobs,
            employed: self.employed,
            basic: self.basic,
            luxury: self.luxury,
        }
    }
}
