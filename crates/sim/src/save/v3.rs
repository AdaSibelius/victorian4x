//! Version 3 (M3): one income tax for all, and nothing written down about who ordered, offered,
//! earned, or moved what. Types whose shape has not changed since are used as they are; whoever
//! changes one must copy the old shape here first.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use defs::{
    CountryId, Date, GoodId, IdVec, LogEntry, NodeId, PopId, ProfessionId, ProjectId, TechId, Work,
};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;

use super::revive;
use super::v10::widen;
use super::v4::DefsV4;
use crate::state::{
    Buildings, Census, Companies, Countries, Depot, Diplomacy, Forces, Goods, Ledger, Links,
    Livings, LoggedCommand, Market, Nodes, Pops, Project, Savings, Shipment, State, Traffic,
    Unpaid,
};
use crate::World;

#[derive(Deserialize)]
pub(super) struct ContentsV3 {
    defs: DefsV4,
    state: StateV3,
}

#[derive(Deserialize)]
struct StateV3 {
    date: Date,
    days_elapsed: u64,
    seed: u64,
    rng: ChaCha8Rng,
    log: Arc<Vec<LogEntry>>,
    commands: Vec<LoggedCommand>,
    countries: CountriesV3,
    nodes: NodesV3,
    links: Links,
    shipments: Vec<Shipment>,
    buildings: Buildings,
    pops: PopsV3,
}

#[derive(Deserialize)]
struct CountriesV3 {
    treasury: IdVec<CountryId, f64>,
    techs: IdVec<CountryId, BTreeSet<TechId>>,
    research: IdVec<CountryId, Option<TechId>>,
    tariffs: IdVec<CountryId, IdVec<CountryId, IdVec<GoodId, f64>>>,
    ledger: IdVec<CountryId, LedgerV3>,
}

#[derive(Deserialize)]
struct LedgerV3 {
    opening: f64,
    posted: [f64; 6],
}

#[derive(Deserialize)]
struct NodesV3 {
    owner: IdVec<NodeId, Option<CountryId>>,
    market: IdVec<NodeId, MarketV3>,
    harvest: IdVec<NodeId, f64>,
    projects: IdVec<NodeId, Vec<ProjectV3>>,
    depot: IdVec<NodeId, Depot>,
    berths: IdVec<NodeId, Traffic>,
}

/// Also the shape of version 2.
#[derive(Deserialize)]
pub(super) struct MarketV3 {
    price: Goods,
    previous_price: Goods,
    supply: Goods,
    demand: Goods,
    sold: Goods,
}

#[derive(Deserialize)]
struct ProjectV3 {
    work: Work,
    delivered: Goods,
    days_worked: u32,
}

/// Also the shape of version 2.
#[derive(Deserialize)]
pub(super) struct PopsV3 {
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
}

impl ContentsV3 {
    /// Everything goes on as it was. What the old version did not write down stays unexplained
    /// until the next market.
    pub(super) fn migrate(self) -> World {
        let (defs, old) = (self.defs.migrate(), self.state);
        let mut countries = Countries::new(
            &defs,
            old.countries.treasury,
            old.countries.techs,
            old.countries.research,
        );
        countries.tariffs = old.countries.tariffs;
        countries.ledger = old
            .countries
            .ledger
            .iter()
            .map(|ledger| Ledger {
                opening: ledger.opening,
                posted: widen(&ledger.posted),
                sources: BTreeMap::new(),
            })
            .collect();
        let mut nodes = Nodes::new(&defs, old.nodes.owner);
        nodes.market = old.nodes.market.iter().map(MarketV3::migrate).collect();
        nodes.harvest = old.nodes.harvest;
        nodes.depot = old.nodes.depot;
        nodes.berths = old.nodes.berths;
        let queues = old.nodes.projects.iter().map(|queue| {
            let projects = queue
                .iter()
                .map(|old| (old.work, old.delivered.clone(), old.days_worked));
            projects.collect()
        });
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

impl MarketV3 {
    pub(super) fn migrate(&self) -> Market {
        let nothing: Goods = self.demand.iter().map(|_| 0.0).collect();
        Market {
            price: self.price.clone(),
            previous_price: self.previous_price.clone(),
            level: 1.0,
            supply: self.supply.clone(),
            demand: self.demand.clone(),
            sold: self.sold.clone(),
            offers: BTreeMap::new(),
            orders: std::array::from_fn(|_| nothing.clone()),
        }
    }
}

impl PopsV3 {
    pub(super) fn migrate(self) -> Pops {
        Pops {
            savings: self.wealth.iter().copied().map(Savings::opening).collect(),
            census: self.size.iter().copied().map(Census::before).collect(),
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
            livings: self.employed.iter().map(|_| Livings::default()).collect(),
            employed: self.employed,
            basic: self.basic,
            luxury: self.luxury,
        }
    }
}

impl Nodes {
    /// Fill the queues of an older save, numbering their projects node by node.
    pub(super) fn restore_projects(&mut self, queues: Vec<Vec<(Work, Goods, u32)>>) {
        for (queue, old) in self.projects.iter_mut().zip(queues) {
            for (work, delivered, days_worked) in old {
                queue.push(Project {
                    id: ProjectId(self.projects_queued),
                    work,
                    delivered,
                    days_worked,
                    days_paid: 0.0,
                    purse: None,
                });
                self.projects_queued += 1;
            }
        }
    }
}
