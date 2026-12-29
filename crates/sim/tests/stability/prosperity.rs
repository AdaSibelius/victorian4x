//! The operator's targets for how well people live from 1836 to 1914 (issue #41): each country has
//! to meet its own, whatever the average of all.

use std::sync::Arc;

use defs::{CountryId, Date, Defs, PopId};
use sim::{State, World};

use crate::{occupations, CHANNEL_1836};

/// The bounds for one country, for every seed. Shares are averages over the weeks of a decade.
struct Targets {
    country: &'static str,
    /// The most workers without any living, owners not counted, from 1836 to 1845.
    without_living_at_first: f64,
    /// The same from 1906 to 1914.
    without_living_at_last: f64,
    /// The least of their basic needs, by cost at base prices, that people get from 1906 to 1914.
    needs_met_at_last: f64,
    /// The least people under its rule in 1914 for each that it started with.
    growth: f64,
}

const TARGETS: [Targets; 3] = [
    Targets {
        country: "britain",
        without_living_at_first: 0.10,
        without_living_at_last: 0.25,
        needs_met_at_last: 0.60,
        growth: 1.20,
    },
    Targets {
        country: "france",
        without_living_at_first: 0.05,
        without_living_at_last: 0.20,
        needs_met_at_last: 0.75,
        growth: 2.20,
    },
    Targets {
        country: "prussia",
        without_living_at_first: 0.05,
        without_living_at_last: 0.25,
        needs_met_at_last: 0.70,
        growth: 1.75,
    },
];

/// Sums over the weeks of some years.
#[derive(Clone, Copy, Default)]
struct Decade {
    workers: f64,
    without_living: f64,
    people: f64,
    fed: f64,
}

impl Decade {
    fn add_week(&mut self, state: &State, defs: &Defs, country: CountryId) {
        for pop in state.pops.node.ids() {
            if state.nodes.owner[state.pops.node[pop]] != Some(country) {
                continue;
            }
            let people = state.pops.size[pop];
            self.people += people;
            self.fed += people * needs_met(state, defs, pop);
            let profession = state.pops.profession[pop];
            if defs.economy.population.owners.contains(&profession) {
                continue;
            }
            let workers = people * defs.economy.labor.workforce_share;
            let livings = &state.pops.livings[pop];
            let living = state.pops.employed[pop]
                + livings.office
                + livings.army
                + livings.service
                + livings.land
                + livings.transport
                + livings.building;
            self.workers += workers;
            self.without_living += (workers - living).max(0.0);
        }
    }
}

fn needs_met(state: &State, defs: &Defs, pop: PopId) -> f64 {
    let needs = &defs.professions[state.pops.profession[pop]].basic_needs;
    let (mut met, mut all) = (0.0, 0.0);
    for (need, share) in needs.iter().zip(&state.pops.basic[pop]) {
        let cost = need.amount * defs.goods[need.good].base_price;
        met += cost * share;
        all += cost;
    }
    met / all
}

/// People under the rule of a country today.
fn subjects(state: &State, country: CountryId) -> f64 {
    let ours = |pop: &PopId| state.nodes.owner[state.pops.node[*pop]] == Some(country);
    let pops = state.pops.node.ids().filter(ours);
    pops.map(|pop| state.pops.size[pop]).sum()
}

/// Britain is played by somebody who does nothing.
pub fn check(seed: u64) {
    let defs = Arc::clone(&CHANNEL_1836);
    let country_of = |key| {
        let mut countries = defs.scenario.countries.ids();
        let found = countries.find(|id| defs.scenario.countries[*id].key == key);
        found.expect("the scenario has it")
    };
    let countries = TARGETS.map(|targets| country_of(targets.country));
    assert_eq!(defs.scenario.player, Some(countries[0]));

    let mut world = World::new(Arc::clone(&defs), seed);
    let start = countries.map(|country| subjects(world.state(), country));
    let [until_1846, from_1906, end] =
        [1846, 1906, 1914].map(|year| Date::new(year, 1, 1).expect("New Year's Day"));
    // The first and the last decade of each country, with the years between them.
    let mut lives = [[Decade::default(); 3]; 3];
    let mut work = [[occupations::Decade::default(); 3]; 3];
    let mut poorest = [f64::INFINITY; 3];
    while world.state().date < end {
        world.tick_day();
        let state = world.state();
        let decade = match state.date {
            date if date < until_1846 => 0,
            date if date >= from_1906 => 2,
            _ => 1,
        };
        if state.date.is_first_of_month() {
            for (country, work) in countries.iter().zip(&mut work) {
                work[decade].add_month(state, *country);
            }
        }
        if !state.days_elapsed.is_multiple_of(7) {
            continue;
        }
        for (place, country) in countries.into_iter().enumerate() {
            poorest[place] = poorest[place].min(state.countries.treasury[country]);
            lives[place][decade].add_week(state, &defs, country);
            work[place][decade].add_week(state, &defs, country);
        }
    }

    let mut missed = Vec::new();
    for (place, targets) in TARGETS.iter().enumerate() {
        let [first, _, last] = &lives[place];
        let growth = subjects(world.state(), countries[place]) / start[place];
        let at_first = first.without_living / first.workers;
        let at_last = last.without_living / last.workers;
        let met = last.fed / last.people;
        let debt = -poorest[place];
        let results = [
            (
                "no living until 1845",
                at_first,
                at_first <= targets.without_living_at_first,
            ),
            (
                "no living from 1906",
                at_last,
                at_last <= targets.without_living_at_last,
            ),
            ("needs met from 1906", met, met >= targets.needs_met_at_last),
            (
                "people in 1914 for each in 1836",
                growth,
                growth >= targets.growth,
            ),
            ("pounds of debt", debt, debt <= 0.0),
        ];
        let failed = results.into_iter().filter(|(_, _, is_met)| !is_met);
        missed.extend(
            failed.map(|(what, value, _)| format!("{}: {value:.3} {what}", targets.country)),
        );
        let failed = occupations::missed(&occupations::TARGETS[place], &work[place]);
        let failed = failed.into_iter();
        missed
            .extend(failed.map(|(what, value)| format!("{}: {value:.4} {what}", targets.country)));
    }
    assert!(missed.is_empty(), "seed {seed}: {}", missed.join("; "));
}
