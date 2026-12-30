//! The state of version 11.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use defs::{CountryId, Date, Defs, IdVec, IgId, LogEntry, Posting, TechId};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;

use super::rules::{LawSetV11, RatesV11};
use crate::save::v10::widen;
use crate::save::v13::DiplomacyV13;
use crate::state::{
    Averages, Bank, Buildings, Companies, Countries, Forces, Goods, Ledger, Links, LoggedCommand,
    Nodes, Pops, PublicDebt, Research, Shipments, Source, Standing, State,
};

#[derive(Deserialize)]
pub(super) struct StateV11 {
    date: Date,
    days_elapsed: u64,
    seed: u64,
    rng: ChaCha8Rng,
    log: Arc<Vec<LogEntry>>,
    commands: Vec<LoggedCommand>,
    countries: CountriesV11,
    nodes: Nodes,
    links: Links,
    shipments: Shipments,
    buildings: Buildings,
    pops: Pops,
    forces: Forces,
    diplomacy: DiplomacyV13,
}

#[derive(Deserialize)]
struct CountriesV11 {
    treasury: IdVec<CountryId, f64>,
    techs: IdVec<CountryId, BTreeSet<TechId>>,
    research: IdVec<CountryId, Research>,
    laws: IdVec<CountryId, LawSetV11>,
    standing: IdVec<CountryId, IdVec<IgId, Standing>>,
    tariffs: IdVec<CountryId, IdVec<CountryId, Goods>>,
    rates: IdVec<CountryId, RatesV11<f64>>,
    automated: IdVec<CountryId, bool>,
    ledger: IdVec<CountryId, LedgerV11>,
    averages: IdVec<CountryId, Averages>,
    debt: IdVec<CountryId, PublicDebt>,
    bank: IdVec<CountryId, Bank>,
}

#[derive(Deserialize)]
struct LedgerV11 {
    opening: f64,
    posted: [f64; 20],
    sources: BTreeMap<(Posting, Source), f64>,
}

impl StateV11 {
    pub(super) fn migrate(self, defs: &Defs) -> State {
        State {
            date: self.date,
            days_elapsed: self.days_elapsed,
            seed: self.seed,
            rng: self.rng,
            log: self.log,
            commands: self.commands,
            countries: self.countries.migrate(defs),
            nodes: self.nodes,
            links: self.links,
            shipments: self.shipments,
            buildings: self.buildings,
            pops: self.pops,
            forces: self.forces,
            diplomacy: self.diplomacy.migrate(),
            companies: Companies::default(),
        }
    }
}

impl CountriesV11 {
    /// Profits stay free of tax until somebody changes that, and no company gets a subsidy.
    fn migrate(self, defs: &Defs) -> Countries {
        let rates = self.rates.into_iter().map(|old| old.migrate(0.0, 0.0));
        let ledger = self.ledger.into_iter().map(|old| Ledger {
            opening: old.opening,
            posted: widen(&old.posted),
            sources: old.sources,
        });
        Countries {
            rates: rates.collect(),
            ledger: ledger.collect(),
            laws: LawSetV11::migrate_all(self.laws, defs),
            treasury: self.treasury,
            techs: self.techs,
            research: self.research,
            standing: self.standing,
            tariffs: self.tariffs,
            automated: self.automated,
            averages: self.averages,
            debt: self.debt,
            bank: self.bank,
        }
    }
}
