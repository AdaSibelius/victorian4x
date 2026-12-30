//! The state of version 10, and the parts of it that older versions share.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use defs::{
    BuildingId, CountryId, Date, Defs, GoodId, IdVec, IgId, LawId, LogEntry, NodeId, PopId,
    Posting, TechId,
};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;

use super::people::PopsV10;
use crate::save::v11::LawSetV11;
use crate::save::v13::DiplomacyV13;
use crate::state::{
    Buildings, Colony, Companies, Countries, Depot, Forces, Goods, Ledger, Links, LoggedCommand,
    Market, Mood, Nodes, Project, Research, Shipments, Source, Standing, State, Traffic,
};

#[derive(Deserialize)]
pub(super) struct StateV10 {
    date: Date,
    days_elapsed: u64,
    seed: u64,
    rng: ChaCha8Rng,
    log: Arc<Vec<LogEntry>>,
    commands: Vec<LoggedCommand>,
    countries: CountriesV10,
    nodes: NodesV10,
    links: Links,
    shipments: Shipments,
    buildings: Buildings,
    pops: PopsV10,
    forces: Forces,
    diplomacy: DiplomacyV13,
}

#[derive(Deserialize)]
pub(in crate::save) struct CountriesV10 {
    pub(in crate::save) treasury: IdVec<CountryId, f64>,
    pub(in crate::save) techs: IdVec<CountryId, BTreeSet<TechId>>,
    pub(in crate::save) research: IdVec<CountryId, Research>,
    pub(in crate::save) laws: IdVec<CountryId, LawSetV11>,
    pub(in crate::save) standing: IdVec<CountryId, IdVec<IgId, StandingV10>>,
    pub(in crate::save) tariffs: IdVec<CountryId, IdVec<CountryId, Goods>>,
    pub(in crate::save) income_tax: IdVec<CountryId, f64>,
    pub(in crate::save) ledger: IdVec<CountryId, LedgerV10>,
}

#[derive(Deserialize)]
pub(in crate::save) struct LedgerV10 {
    pub(in crate::save) opening: f64,
    pub(in crate::save) posted: [f64; 9],
    pub(in crate::save) sources: BTreeMap<(Posting, Source), f64>,
}

/// Also the shape of versions 5 to 9.
#[derive(Deserialize)]
pub(in crate::save) struct StandingV10 {
    backing: BTreeMap<PopId, f64>,
    favor: BTreeMap<LawId, f64>,
    mood: MoodV10,
}

#[derive(Deserialize)]
struct MoodV10 {
    living: f64,
    real_wage: f64,
    income_tax: f64,
    laws: BTreeMap<LawId, f64>,
    tariffs: BTreeMap<GoodId, f64>,
}

#[derive(Deserialize)]
pub(in crate::save) struct NodesV10 {
    pub(in crate::save) owner: IdVec<NodeId, Option<CountryId>>,
    pub(in crate::save) market: IdVec<NodeId, MarketV10>,
    pub(in crate::save) harvest: IdVec<NodeId, f64>,
    pub(in crate::save) projects: IdVec<NodeId, Vec<Project>>,
    pub(in crate::save) projects_queued: u32,
    pub(in crate::save) depot: IdVec<NodeId, Depot>,
    pub(in crate::save) berths: IdVec<NodeId, Traffic>,
    pub(in crate::save) colony: IdVec<NodeId, Option<Colony>>,
}

/// Also the shape of versions 4 to 9.
#[derive(Deserialize)]
pub(in crate::save) struct MarketV10 {
    price: Goods,
    previous_price: Goods,
    supply: Goods,
    demand: Goods,
    sold: Goods,
    offers: BTreeMap<(GoodId, BuildingId), f64>,
    orders: [Goods; 5],
}

/// Nothing was posted under the kinds of income and spending added since.
pub(in crate::save) fn widen<const N: usize>(posted: &[f64]) -> [f64; N] {
    let mut all = [0.0; N];
    all[..posted.len()].copy_from_slice(posted);
    all
}

/// Countries that nobody plays set their own rates from now on, as they did before, and a player
/// still sets theirs. The last week stands for all before it.
pub(in crate::save) fn take_over_budgets(countries: &mut Countries, defs: &Defs) {
    for country in countries.treasury.ids() {
        let played = defs.scenario.player == Some(country);
        countries.automated[country] = defs.ai.enabled && !played;
        countries.averages[country] = countries.ledger[country].averages();
    }
}

impl StateV10 {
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

impl CountriesV10 {
    /// No country has bonds or a bank with notes yet. Research goes on as it was.
    pub(in crate::save) fn migrate(self, defs: &Defs) -> Countries {
        let idle: IdVec<CountryId, Option<TechId>> = self.techs.iter().map(|_| None).collect();
        let mut countries = Countries::new(defs, self.treasury, self.techs, idle);
        countries.research = self.research;
        countries.laws = LawSetV11::migrate_all(self.laws, defs);
        let standing = self.standing.into_iter();
        let standing = standing.map(|groups| groups.into_iter().map(StandingV10::migrate));
        countries.standing = standing.map(Iterator::collect).collect();
        countries.tariffs = self.tariffs;
        for (country, rate) in self.income_tax.ids().zip(self.income_tax.iter()) {
            countries.rates[country].income_tax = *rate;
        }
        countries.ledger = self.ledger.into_iter().map(LedgerV10::migrate).collect();
        take_over_budgets(&mut countries, defs);
        countries
    }
}

impl LedgerV10 {
    pub(in crate::save) fn migrate(self) -> Ledger {
        Ledger {
            opening: self.opening,
            posted: widen(&self.posted),
            sources: self.sources,
        }
    }
}

impl StandingV10 {
    fn migrate(self) -> Standing {
        Standing {
            backing: self.backing,
            favor: self.favor,
            mood: Mood {
                living: self.mood.living,
                real_wage: self.mood.real_wage,
                income_tax: self.mood.income_tax,
                bankruptcy: 0.0,
                laws: self.mood.laws,
                tariffs: self.mood.tariffs,
            },
        }
    }
}

impl NodesV10 {
    pub(in crate::save) fn migrate(self, defs: &Defs) -> Nodes {
        Nodes {
            market: self.market.into_iter().map(MarketV10::migrate).collect(),
            harvest: self.harvest,
            projects: self.projects,
            projects_queued: self.projects_queued,
            depot: self.depot,
            berths: self.berths,
            colony: self.colony,
            ..Nodes::new(defs, self.owner)
        }
    }
}

impl MarketV10 {
    pub(in crate::save) fn migrate(self) -> Market {
        Market {
            price: self.price,
            previous_price: self.previous_price,
            level: 1.0,
            supply: self.supply,
            demand: self.demand,
            sold: self.sold,
            offers: self.offers,
            orders: self.orders,
        }
    }
}
