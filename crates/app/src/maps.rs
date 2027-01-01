//! The maps that a campaign can start on.

use std::path::Path;
use std::sync::Arc;

use defs::{Control, CountryId, Defs, IdVec, Scenario};
use sim::World;

/// Relative to the folder the game is started from, as in the CLI.
const DATA: &str = "data";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Map {
    Earth,
    NorthAtlantic,
}

impl Map {
    pub const ALL: [Self; 2] = [Self::Earth, Self::NorthAtlantic];

    pub fn name(self) -> &'static str {
        match self {
            Self::Earth => "Earth",
            Self::NorthAtlantic => "North Atlantic",
        }
    }

    /// The map of a saved campaign, which has its definitions but not their name: only the Earth
    /// reaches to China.
    pub fn of(scenario: &Scenario) -> Self {
        if scenario.nodes.iter().any(|node| node.key == "beijing") {
            Self::Earth
        } else {
            Self::NorthAtlantic
        }
    }

    pub fn load(self) -> Result<Defs, defs::DefsError> {
        let folder = Path::new(DATA);
        match self {
            Self::Earth => defs::load_defs(folder),
            Self::NorthAtlantic => defs::load_defs(&folder.join("north_atlantic")),
        }
    }
}

/// What a country has on the first day.
#[derive(Clone, Debug, PartialEq)]
pub struct Opening {
    pub country: CountryId,
    pub name: String,
    pub capital: String,
    pub is_great_power: bool,
    pub places: usize,
    pub people: u64,
    pub treasury: f64,
    /// Only Earth has measured ones.
    pub weekly_revenue: Option<f64>,
    pub debt: f64,
}

/// All countries: the great powers in the order of the scenario, then the others by their people.
pub fn openings(defs: &Arc<Defs>) -> Vec<Opening> {
    let scenario = &defs.scenario;
    let owner = |node| match scenario.nodes[node].control {
        Control::Country(country) => Some(country),
        Control::Frontier => None,
    };
    let mut places: IdVec<CountryId, usize> = scenario.countries.iter().map(|_| 0).collect();
    for country in scenario.nodes.ids().filter_map(owner) {
        places[country] += 1;
    }
    let mut people: IdVec<CountryId, u64> = scenario.countries.iter().map(|_| 0).collect();
    for pop in &scenario.pops {
        if let Some(country) = owner(pop.node) {
            people[country] += u64::from(pop.size);
        }
    }
    // The seed decides what happens later, not who is a great power.
    let great_powers = World::new(Arc::clone(defs), 0).great_powers();
    let mut openings: Vec<_> = scenario
        .countries
        .ids()
        .map(|country| {
            let def = &scenario.countries[country];
            Opening {
                country,
                name: def.name.clone(),
                capital: scenario.nodes[def.capital].name.clone(),
                is_great_power: great_powers.contains(&country),
                places: places[country],
                people: people[country],
                treasury: def.treasury,
                weekly_revenue: def.weekly.map(|weekly| weekly.revenue),
                debt: def.debts.iter().map(|(_, pounds)| pounds).sum::<f64>(),
            }
        })
        .collect();
    openings.sort_by_key(|it| match it.is_great_power {
        true => (0, 0),
        false => (1, u64::MAX - it.people),
    });
    openings
}
