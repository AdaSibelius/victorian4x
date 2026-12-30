//! The state of version 9.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use defs::{
    CountryId, Date, Defs, IdVec, IgId, LogEntry, NodeId, PopId, Posting, ProfessionId, ProjectId,
    TechId, Work,
};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;

use super::LawSetV9;
use crate::save::v10::{widen, CountriesV10, LedgerV10, MarketV10, NodesV10, StandingV10};
use crate::save::v13::DiplomacyV13;
use crate::state::{
    Buildings, Census, Colony, Companies, Countries, Depot, Forces, Goods, Links, Livings,
    LoggedCommand, Nodes, Pops, Project, Research, Savings, Shipments, Source, State, Traffic,
    Unpaid,
};

#[derive(Deserialize)]
pub(super) struct StateV9 {
    date: Date,
    days_elapsed: u64,
    seed: u64,
    rng: ChaCha8Rng,
    log: Arc<Vec<LogEntry>>,
    commands: Vec<LoggedCommand>,
    countries: CountriesV9,
    nodes: NodesV9,
    links: Links,
    shipments: Shipments,
    buildings: Buildings,
    pops: PopsV9,
    forces: Forces,
    diplomacy: DiplomacyV13,
}

#[derive(Deserialize)]
struct CountriesV9 {
    treasury: IdVec<CountryId, f64>,
    techs: IdVec<CountryId, BTreeSet<TechId>>,
    research: IdVec<CountryId, Research>,
    laws: IdVec<CountryId, LawSetV9>,
    standing: IdVec<CountryId, IdVec<IgId, StandingV10>>,
    tariffs: IdVec<CountryId, IdVec<CountryId, Goods>>,
    income_tax: IdVec<CountryId, f64>,
    ledger: IdVec<CountryId, LedgerV9>,
}

#[derive(Deserialize)]
struct LedgerV9 {
    opening: f64,
    posted: [f64; 8],
    sources: BTreeMap<(Posting, Source), f64>,
}

#[derive(Deserialize)]
struct NodesV9 {
    owner: IdVec<NodeId, Option<CountryId>>,
    market: IdVec<NodeId, MarketV10>,
    harvest: IdVec<NodeId, f64>,
    projects: IdVec<NodeId, Vec<ProjectV9>>,
    projects_queued: u32,
    depot: IdVec<NodeId, Depot>,
    berths: IdVec<NodeId, Traffic>,
    colony: IdVec<NodeId, Option<Colony>>,
}

#[derive(Deserialize)]
struct ProjectV9 {
    id: ProjectId,
    work: Work,
    delivered: Goods,
    days_worked: u32,
    purse: Option<f64>,
}

#[derive(Deserialize)]
struct PopsV9 {
    node: IdVec<PopId, NodeId>,
    profession: IdVec<PopId, ProfessionId>,
    size: IdVec<PopId, f64>,
    wealth: IdVec<PopId, f64>,
    wage: IdVec<PopId, f64>,
    previous_wage: IdVec<PopId, f64>,
    labor_scarcity: IdVec<PopId, f64>,
    jobs: IdVec<PopId, f64>,
    employed: IdVec<PopId, f64>,
    livings: IdVec<PopId, LivingsV9>,
    basic: IdVec<PopId, Vec<f64>>,
    luxury: IdVec<PopId, Vec<f64>>,
    savings: IdVec<PopId, SavingsV9>,
    census: IdVec<PopId, CensusV9>,
}

#[derive(Deserialize)]
struct LivingsV9 {
    office: f64,
    army: f64,
    service: f64,
    land: f64,
}

#[derive(Deserialize)]
struct SavingsV9 {
    opening: f64,
    wages: f64,
    dividends: f64,
    freight: f64,
    state_pay: f64,
    service: f64,
    tax: f64,
    basic_needs: f64,
    luxuries: f64,
    services_bought: f64,
    backing: f64,
    moved: f64,
}

#[derive(Deserialize)]
struct CensusV9 {
    before: f64,
    moved: f64,
    retrained: f64,
    births: f64,
    deaths: f64,
    hunger_deaths: f64,
}

impl StateV9 {
    pub(super) fn migrate(self, defs: &Defs) -> State {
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

impl CountriesV9 {
    fn migrate(self, defs: &Defs) -> Countries {
        let ledgers = self.ledger.into_iter().map(|old| LedgerV10 {
            opening: old.opening,
            posted: widen(&old.posted),
            sources: old.sources,
        });
        let countries = CountriesV10 {
            ledger: ledgers.collect(),
            treasury: self.treasury,
            techs: self.techs,
            research: self.research,
            laws: LawSetV9::migrate_all(self.laws, defs),
            standing: self.standing,
            tariffs: self.tariffs,
            income_tax: self.income_tax,
        };
        countries.migrate(defs)
    }
}

impl NodesV9 {
    /// Work under way waits for the first crew.
    fn migrate(self, defs: &Defs) -> Nodes {
        let project = |old: ProjectV9| Project {
            id: old.id,
            work: old.work,
            delivered: old.delivered,
            days_worked: old.days_worked,
            days_paid: 0.0,
            purse: old.purse,
        };
        let queues = self.projects.into_iter();
        let nodes = NodesV10 {
            projects: queues
                .map(|queue| queue.into_iter().map(project).collect())
                .collect(),
            owner: self.owner,
            market: self.market,
            harvest: self.harvest,
            projects_queued: self.projects_queued,
            depot: self.depot,
            berths: self.berths,
            colony: self.colony,
        };
        nodes.migrate(defs)
    }
}

impl PopsV9 {
    fn migrate(self) -> Pops {
        let livings = self.livings.into_iter().map(|old| Livings {
            office: old.office,
            army: old.army,
            service: old.service,
            land: old.land,
            ..Livings::default()
        });
        let savings = self.savings.into_iter().map(|old| Savings {
            opening: old.opening,
            wages: old.wages,
            dividends: old.dividends,
            freight: old.freight,
            state_pay: old.state_pay,
            service: old.service,
            tax: old.tax,
            basic_needs: old.basic_needs,
            luxuries: old.luxuries,
            services_bought: old.services_bought,
            backing: old.backing,
            moved: old.moved,
            ..Savings::default()
        });
        let census = self.census.into_iter().map(|old| Census {
            before: old.before,
            moved: old.moved,
            retrained: old.retrained,
            births: old.births,
            deaths: old.deaths,
            hunger_deaths: old.hunger_deaths,
            ..Census::default()
        });
        Pops {
            livings: livings.collect(),
            savings: savings.collect(),
            census: census.collect(),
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
