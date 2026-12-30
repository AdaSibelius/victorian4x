//! The operator's targets for treasuries, debts, and prices from 1836 to 1914 on the small map
//! (issue #46, ADR-064), and how a campaign is measured against them. The `stability` tests and
//! `cli --measure` share it, so that both mean the same by a miss.

use std::ops::RangeInclusive;

use defs::{CountryId, Posting};
use sim::{State, World};

/// The bounds for one country in every period of [`PERIODS`].
pub struct Targets {
    pub country: &'static str,
    /// The treasury in weeks of regular spending.
    treasury: RangeInclusive<f64>,
    /// Years of revenue.
    debt: RangeInclusive<f64>,
    /// The most of its revenue that interest takes.
    interest: f64,
    /// What people pay, as a share of what the same goods cost at base prices.
    prices: RangeInclusive<f64>,
}

pub const TARGETS: [Targets; 3] = [
    Targets {
        country: "britain",
        treasury: 6.0..=20.0,
        debt: 0.3..=1.5,
        interest: 0.06,
        prices: 0.6..=1.0,
    },
    Targets {
        country: "france",
        treasury: 6.0..=20.0,
        debt: 0.3..=3.5,
        interest: 0.12,
        prices: 0.6..=1.35,
    },
    Targets {
        country: "prussia",
        treasury: 6.0..=20.0,
        debt: 0.3..=1.5,
        interest: 0.06,
        prices: 0.6..=1.0,
    },
];

/// New Year's Days between which everything is averaged.
pub const PERIODS: [i32; 4] = [1836, 1866, 1906, 1914];

/// Weeks in the treasury, years of debt, share of interest, and prices paid.
pub type Figures = [f64; 4];

impl Targets {
    /// In the order of [`Figures`].
    fn bounds(&self) -> [(&'static str, RangeInclusive<f64>); 4] {
        [
            ("weeks of spending in the treasury", self.treasury.clone()),
            ("years of revenue owed", self.debt.clone()),
            ("of its revenue spent on interest", 0.0..=self.interest),
            ("of base prices paid", self.prices.clone()),
        ]
    }

    /// Every target that is missed by more than `leeway`, a share of its bound, between two New
    /// Year's Days.
    pub fn missed(&self, period: &[i32], figures: &Figures, leeway: f64) -> Vec<String> {
        let (from, until, country) = (period[0], period[1], self.country);
        let bounds = self.bounds();
        let missed = bounds.iter().zip(figures).filter(|((_, bounds), value)| {
            let (least, most) = (bounds.start(), bounds.end());
            !(least * (1.0 - leeway)..=most * (1.0 + leeway)).contains(value)
        });
        let named =
            missed.map(|((what, _), value)| format!("{from}-{until} {country}: {value:.3} {what}"));
        named.collect()
    }
}

/// Sums over the weeks of a period.
#[derive(Clone, Copy, Default)]
pub struct Sums {
    weeks: f64,
    treasury: f64,
    treasury_of_all: f64,
    debt: f64,
    interest: f64,
    revenue: f64,
    prices: f64,
}

impl Sums {
    /// Call it on the day before the next week begins, when everything of this one is posted.
    /// `money` is that of [`money`].
    pub fn add_week(&mut self, world: &World, country: CountryId, money: f64) {
        let countries = &world.state().countries;
        let (treasury, averages) = (countries.treasury[country], countries.averages[country]);
        self.weeks += 1.0;
        self.treasury += treasury / averages.regular_spending;
        self.treasury_of_all += treasury / money;
        self.debt += world.explain_debt_years(country, None);
        self.interest -= countries.ledger[country].posted[Posting::Interest as usize];
        self.revenue += averages.revenue;
        self.prices += world.explain_prices_paid(country, None);
    }

    pub fn figures(&self) -> Figures {
        let average = |sum: f64| sum / self.weeks;
        [
            average(self.treasury),
            average(self.debt),
            self.interest / self.revenue,
            average(self.prices),
        ]
    }

    /// The part of all money that the treasury held on average.
    pub fn share_of_all_money(&self) -> f64 {
        self.treasury_of_all / self.weeks
    }
}

/// In all treasuries and purses, notes included.
pub fn money(state: &State) -> f64 {
    let treasuries: f64 = state.countries.treasury.iter().sum();
    let firms: f64 = state.buildings.cash.iter().sum();
    let pops: f64 = state.pops.wealth.iter().sum();
    let projects = state.nodes.projects.iter().flatten();
    let owners: f64 = projects.filter_map(|project| project.purse).sum();
    let companies: f64 = state.companies.cash.iter().sum();
    treasuries + firms + companies + pops + owners
}
