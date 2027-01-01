//! What people of each country lived on and how well, in each period of a campaign.

use std::collections::BTreeMap;

use defs::{CountryId, Date};
use serde::Serialize;
use sim::World;

use super::budgets::new_year;
use super::iso;
use super::living_targets::{people, Course, Sums, PERIODS, TARGETS};

/// Campaigns up to this long are measured year by year.
const SHORT: i32 = 10;

/// Averages over the weeks of one period. Shares are of all workers.
#[derive(Serialize)]
pub struct Living {
    country: String,
    from: String,
    until: String,
    on_land: f64,
    in_industry: f64,
    in_transport: f64,
    without_living: f64,
    living_standard: f64,
    people: f64,
}

pub struct Livings {
    /// New Year's Days between the periods.
    periods: Vec<Date>,
    /// By position of the period.
    sums: BTreeMap<(usize, CountryId), Sums>,
    people_at_start: BTreeMap<CountryId, f64>,
}

impl Livings {
    /// Before the first day of a campaign.
    pub fn new(world: &World, end: Date) -> Self {
        let start = world.state().date;
        let countries = world.defs().scenario.countries.ids();
        let years = [start, end].map(|date| <(i32, u8, u8)>::from(date).0);
        let years = if years[1] - years[0] <= SHORT {
            (years[0]..=years[1]).collect()
        } else {
            PERIODS.to_vec()
        };
        Self {
            periods: years.into_iter().map(new_year).collect(),
            sums: BTreeMap::new(),
            people_at_start: countries
                .map(|country| (country, people(world.state(), country)))
                .collect(),
        }
    }

    /// After a tick that began on `yesterday`.
    pub fn day_passed(&mut self, world: &World, yesterday: Date) {
        if world.state().days_elapsed % 7 != 6 {
            return;
        }
        let mut periods = self.periods.windows(2);
        let Some(period) = periods.position(|period| (period[0]..period[1]).contains(&yesterday))
        else {
            return;
        };
        for country in world.defs().scenario.countries.ids() {
            let sums = self.sums.entry((period, country)).or_default();
            sums.add_week(world, country);
        }
    }

    /// The figures, and every target that was missed if the campaign ends in 1914 and each country
    /// has its own.
    pub fn finish(&self, world: &World, played: &str) -> (Vec<Living>, Vec<String>) {
        let end = world.state().date;
        let figures = self.sums.iter().map(|((period, country), sums)| {
            let figures = sums.figures();
            Living {
                country: world.defs().scenario.countries[*country].key.clone(),
                from: iso(self.periods[*period]),
                until: iso(self.periods[period + 1].min(end)),
                on_land: figures.land,
                in_industry: figures.industry,
                in_transport: figures.transport,
                without_living: figures.without_living,
                living_standard: figures.living_standard,
                people: figures.people,
            }
        });
        (figures.collect(), self.missed(world, played))
    }

    fn missed(&self, world: &World, played: &str) -> Vec<String> {
        let (scenario, state) = (&world.defs().scenario, world.state());
        let last = PERIODS.len() - 2;
        let whole = self.periods == PERIODS.map(new_year) && self.periods[last + 1] == state.date;
        let countries = scenario.countries.ids().map(|country| {
            let key = &scenario.countries[country].key;
            let targets = TARGETS.iter().find(|targets| targets.country == key)?;
            Some((country, targets))
        });
        let Some(countries) = countries.collect::<Option<Vec<_>>>().filter(|_| whole) else {
            return Vec::new();
        };
        let missed = countries.into_iter().flat_map(|(country, targets)| {
            let [first, last] = [0, last].map(|period| self.sums[&(period, country)].figures());
            let loses = targets.country == played && played != "britain";
            let growth = people(state, country) / self.people_at_start[&country];
            let course = Course {
                first,
                last,
                growth,
            };
            targets.missed(&course, loses)
        });
        missed.collect()
    }
}

/// Serfdom and slavery that are still the law, one for each country and kind.
pub fn in_bondage(world: &World) -> usize {
    let (laws, defs) = (&world.state().countries.laws, world.defs());
    let laws = laws.iter().flat_map(|laws| laws.each());
    let bondage = laws.filter(|law| defs.governance.laws[*law].effect.is_bondage());
    bondage.count()
}
