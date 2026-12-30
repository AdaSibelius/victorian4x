//! Companies: who owns them, what they run, and what changed their cash.

use std::collections::BTreeMap;

use defs::{
    BuildingId, CompanyId, CountryId, Defs, GoodId, Id, IdVec, IndustryId, LinkId, NodeId,
    ProjectId,
};
use serde::{Deserialize, Serialize};

use super::State;

/// Every country has a carrier, and carriers come first, in the order of the countries. A company
/// that closed stays here without shares, and one founded in its place takes it over.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Companies {
    pub home: IdVec<CompanyId, NodeId>,
    /// `None` for carriers.
    pub industry: IdVec<CompanyId, Option<IndustryId>>,
    /// Pounds.
    pub cash: IdVec<CompanyId, f64>,
    /// By where those live who own them.
    pub shares: IdVec<CompanyId, BTreeMap<NodeId, f64>>,
    /// Pounds that a company keeps for what it wants to build and cannot pay for yet.
    pub saving: IdVec<CompanyId, f64>,
    /// What changed `cash` since the last weekly settlement began.
    pub accounts: IdVec<CompanyId, Accounts>,
    /// The businesses that belong to a company. All others belong to local owners or the state.
    pub sites: BTreeMap<BuildingId, Site>,
    /// The share that specialization added to the output of last week, where it added any.
    pub skill: BTreeMap<BuildingId, f64>,
    /// Projects that a company pays for.
    pub projects: BTreeMap<ProjectId, CompanyId>,
    pub haulage: IdVec<LinkId, Haulage>,
    pub supplies: BTreeMap<(CompanyId, GoodId), Supply>,
    pub charters: BTreeMap<(CountryId, IndustryId), Charter>,
}

/// Pounds. Together they are the cash of a company; spending is negative.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Accounts {
    pub opening: f64,
    /// From its businesses.
    pub passed_on: f64,
    /// From its links: its part of the normal fares, and what full ones charge on top.
    pub fares: f64,
    pub surcharges: f64,
    pub supplies: f64,
    pub profit_tax: f64,
    /// Given to its businesses and projects that ran out of money.
    pub rescues: f64,
    pub shares_sold: f64,
    pub dividends: f64,
    /// Set aside for projects, less what came back.
    pub expansion: f64,
    pub takeovers: f64,
    pub charter_fees: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Site {
    pub company: CompanyId,
    /// Its cash when the last weekly settlement ended.
    pub cash_before: f64,
    /// Pounds a week, averaged over the last months.
    pub earnings: f64,
    /// Weeks in a row in which that was below zero.
    pub losing_weeks: u32,
    /// Pounds passed on to the company last week, and the tax on them.
    pub passed_on: f64,
    pub profit_tax: f64,
}

/// What companies did with a link in the last week.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Haulage {
    /// Pounds of the normal fares, and of what a full link charges on top.
    pub fares: f64,
    pub surcharges: f64,
}

/// A good that a carrier uses up to keep its links in repair, all of it bought at its home. Units.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Supply {
    /// For what its links carried last week.
    pub needed: f64,
    /// At the last market.
    pub used: f64,
    /// Share of what it needed that it got lately.
    pub got: f64,
}

/// The sole right to open new places of an industry in a country.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Charter {
    pub company: CompanyId,
    /// `days_elapsed` of the day it runs out.
    pub until: u64,
}

impl Site {
    pub(crate) fn new(company: CompanyId, cash: f64) -> Self {
        Self {
            company,
            cash_before: cash,
            earnings: 0.0,
            losing_weeks: 0,
            passed_on: 0.0,
            profit_tax: 0.0,
        }
    }
}

impl Companies {
    /// Only carriers, whose shares belong to all owners of their country, one for each person.
    /// `owners` counts them by country and node.
    pub(crate) fn start(defs: &Defs, owners: &BTreeMap<(CountryId, NodeId), f64>) -> Self {
        let mut companies = Self::default();
        let countries = &defs.scenario.countries;
        for country in countries.ids() {
            let of_country = owners.iter().filter(|((of, _), _)| *of == country);
            let mut shares: BTreeMap<_, _> = of_country
                .map(|((_, node), people)| (*node, *people))
                .collect();
            let home = countries[country].capital;
            if shares.is_empty() {
                shares.insert(home, 1.0);
            }
            companies.add(home, None, shares);
        }
        let links = defs.scenario.links.iter();
        companies.haulage = links.map(|_| Haulage::default()).collect();
        companies
    }

    pub(crate) fn add(
        &mut self,
        home: NodeId,
        industry: Option<IndustryId>,
        shares: BTreeMap<NodeId, f64>,
    ) -> CompanyId {
        self.home.push(home);
        self.industry.push(industry);
        self.cash.push(0.0);
        self.shares.push(shares);
        self.saving.push(0.0);
        self.accounts.push(Accounts::default())
    }

    /// Change the cash of a company and write down why.
    pub(crate) fn post(
        &mut self,
        company: CompanyId,
        entry: fn(&mut Accounts) -> &mut f64,
        pounds: f64,
    ) {
        // Like every purse, it is never overdrawn except by a rounding trace, which is dropped.
        self.cash[company] = (self.cash[company] + pounds).max(0.0);
        *entry(&mut self.accounts[company]) += pounds;
    }

    pub(crate) fn open_accounts(&mut self) {
        let accounts = self.cash.iter().map(|cash| Accounts {
            opening: *cash,
            ..Accounts::default()
        });
        self.accounts = accounts.collect();
    }

    /// The company that carries freight for a country.
    pub fn carrier(country: CountryId) -> CompanyId {
        CompanyId(country.0.into())
    }

    pub fn is_open(&self, company: CompanyId) -> bool {
        !self.shares[company].is_empty()
    }

    /// Share that specialization added to the last output of a business.
    pub fn skill_of(&self, building: BuildingId) -> f64 {
        self.skill.get(&building).copied().unwrap_or(0.0)
    }

    pub fn sites_of(&self, company: CompanyId) -> impl Iterator<Item = BuildingId> + '_ {
        let sites = self.sites.iter();
        sites.filter_map(move |(id, site)| (site.company == company).then_some(*id))
    }
}

impl State {
    /// Whose laws hold for a company: a carrier belongs to its country, and any other one to the
    /// country that owns its home.
    pub fn country_of(&self, company: CompanyId) -> Option<CountryId> {
        match self.companies.industry[company] {
            None => CountryId::from_index(company.index()),
            Some(_) => self.nodes.owner[self.companies.home[company]],
        }
    }
}
