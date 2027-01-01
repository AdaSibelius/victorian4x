//! The operator's targets for treasuries, debts, and prices from 1836 to 1914 on the small map
//! (issues #46 and #82, ADR-064 and ADR-093), and how campaigns are measured against them. The
//! `stability` tests and `cli --measure` share it, so that both mean the same by a miss.

use std::array::from_fn;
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

/// What the average of all seeds has to meet.
const AVERAGES: [Targets; 3] = [
    Targets {
        country: "britain",
        treasury: 8.0..=17.0,
        debt: 0.6..=1.3,
        interest: 0.045,
        prices: 0.75..=1.0,
    },
    Targets {
        country: "france",
        treasury: 8.0..=17.0,
        debt: 0.6..=1.3,
        interest: 0.045,
        prices: 0.8..=1.25,
    },
    Targets {
        country: "prussia",
        treasury: 8.0..=17.0,
        debt: 0.6..=1.3,
        interest: 0.045,
        prices: 0.75..=1.0,
    },
];

/// What a single campaign should meet. Few may miss it.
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

/// Years of revenue that no country that acts may owe in any campaign, and the most of its revenue
/// that interest may take. One that never acts may be down to one province by 1914. In about one of
/// 200 campaigns Prussia gives in to France twice, and then owes up to 4.2 years (ADR-094).
const MOST_DEBT: f64 = 4.5;
const MOST_INTEREST: f64 = 0.17;

/// Whose player does nothing. The targets are for these cases together.
pub const PLAYED: [&str; 4] = ["britain", "france", "prussia", "nobody"];
/// The share of campaigns that may miss a target of their own, over all cases: 4 of 80. Rivals who
/// lose provinces in a crisis owe more for years.
const MOST_MISSES: f64 = 0.05;

/// New Year's Days between which everything is averaged.
pub const PERIODS: [i32; 4] = [1836, 1866, 1906, 1914];

/// Weeks in the treasury, years of debt, share of interest, and prices paid.
pub type Figures = [f64; 4];

/// For every period that a campaign covers, what each country had, in the order of the targets.
pub type Results = Vec<[Figures; 3]>;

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

    /// Every target that is missed between two New Year's Days.
    pub fn missed(&self, period: &[i32], figures: &Figures) -> Vec<String> {
        let (from, until, country) = (period[0], period[1], self.country);
        let bounds = self.bounds();
        let figures = bounds.iter().zip(figures);
        let missed = figures.filter(|((_, bounds), value)| !bounds.contains(value));
        let named =
            missed.map(|((what, _), value)| format!("{from}-{until} {country}: {value:.3} {what}"));
        named.collect()
    }
}

/// Every target of its own that a single campaign missed.
pub fn missed(results: &Results) -> Vec<String> {
    missed_of(&TARGETS, results)
}

/// Whether more campaigns than a few missed targets of their own, where `all` are those of all cases.
pub fn too_many_miss(misses: usize, all: usize) -> bool {
    misses as f64 > MOST_MISSES * all as f64
}

/// Every target that the average of these campaigns missed. All cover the same periods.
pub fn missed_on_average(campaigns: &[Results]) -> Vec<String> {
    let average = |period: usize, country: usize, figure: usize| {
        let all = campaigns.iter().map(|all| all[period][country][figure]);
        all.sum::<f64>() / campaigns.len() as f64
    };
    let periods = 0..campaigns.first().map_or(0, Vec::len);
    let averages =
        periods.map(|period| from_fn(|country| from_fn(|figure| average(period, country, figure))));
    missed_of(&AVERAGES, &averages.collect())
}

/// What no campaign may come to, where `played` is a country whose player does nothing, or nobody.
pub fn beyond_limits(played: &str, results: &Results) -> Vec<String> {
    let mut beyond = Vec::new();
    for (period, results) in PERIODS.iter().zip(results) {
        for (targets, [_, debt, interest, _]) in TARGETS.iter().zip(results) {
            let country = targets.country;
            if country != played && (*debt > MOST_DEBT || *interest > MOST_INTEREST) {
                beyond.push(format!(
                    "{country} from {period} on: {debt:.2} years of revenue owed, {interest:.3} of it spent on interest"
                ));
            }
        }
    }
    beyond
}

fn missed_of(targets: &[Targets; 3], results: &Results) -> Vec<String> {
    let periods = PERIODS.windows(2).zip(results);
    let missed = periods.flat_map(|(period, results)| {
        let countries = targets.iter().zip(results);
        countries.flat_map(|(targets, figures)| targets.missed(period, figures))
    });
    missed.collect()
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
