//! The operator's targets for what people live on and how well, from 1836 to 1914 on the small map
//! (issue #81, ADR-091), and how a campaign is measured against them. The `stability` tests and
//! `cli --measure` share it, so that both mean the same by a miss.

use std::ops::RangeInclusive;

use defs::{CountryId, PopId};
use sim::{State, World};

/// The bounds for one country, on average over all seeds. Shares are of all workers.
pub struct Targets {
    pub country: &'static str,
    /// The most on the land from 1906 to 1913. It may not be more than from 1836 to 1845 either.
    land: f64,
    /// The least in mines, mills, and yards from 1906 to 1913.
    industry: f64,
    /// At work on roads, rails, and ships from 1906 to 1913.
    transport: RangeInclusive<f64>,
    /// The least people in 1914 for each that it started with. Nothing binds one that loses provinces.
    growth: f64,
}

pub const TARGETS: [Targets; 3] = [
    Targets {
        country: "britain",
        land: 0.24,
        industry: 0.38,
        transport: 0.025..=0.07,
        growth: 1.20,
    },
    Targets {
        country: "france",
        land: 1.0,
        industry: 0.30,
        transport: 0.02..=0.09,
        growth: 1.20,
    },
    Targets {
        country: "prussia",
        land: 0.38,
        industry: 0.22,
        transport: 0.025..=0.09,
        growth: 1.50,
    },
];

/// The most workers without any living from 1906 to 1913.
const WITHOUT_LIVING: f64 = 0.08;
/// The least standard of living from 1906 to 1913, for each point of it from 1836 to 1845.
const LIVING_KEPT: f64 = 0.90;

/// What a country has to reach that never acts and loses provinces to those who do.
const LOSING_LAND: f64 = 0.45;
const LOSING_INDUSTRY: f64 = 0.15;
const LOSING_WITHOUT_LIVING: f64 = 0.12;
const LOSING_LIVING_KEPT: f64 = 0.85;

/// New Year's Days between which everything is averaged: first and last come the years compared.
pub const PERIODS: [i32; 6] = [1836, 1846, 1866, 1886, 1906, 1914];

/// Whose staff lives off the land, as people on plots do.
const ON_THE_LAND: [&str; 15] = [
    "grain_farm",
    "rice_paddy",
    "cotton_plantation",
    "logging_camp",
    "livestock_ranch",
    "fishery",
    "sugar_plantation",
    "tea_estate",
    "coffee_plantation",
    "tobacco_plantation",
    "silk_plantation",
    "flax_hemp_farm",
    "dye_plantation",
    "palm_rubber_estate",
    "spice_opium_estate",
];
/// Whose staff serves trade or the state.
const SERVICES: [&str; 2] = ["port", "university"];

/// Averages over the weeks of some years.
#[derive(Clone, Copy, Debug, Default)]
pub struct Figures {
    pub land: f64,
    pub industry: f64,
    pub transport: f64,
    /// Owners have no need of one, and enslaved people get their keep.
    pub without_living: f64,
    pub living_standard: f64,
    pub people: f64,
}

/// What a country has to show for a whole campaign.
#[derive(Clone, Copy, Debug, Default)]
pub struct Course {
    /// From 1836 to 1845.
    pub first: Figures,
    /// From 1906 to 1913.
    pub last: Figures,
    /// People in 1914 for each at the start.
    pub growth: f64,
}

impl Targets {
    /// What a country missed. One that `loses` is idle and not Britain, which nobody can reach by
    /// land.
    pub fn missed(&self, course: &Course, loses: bool) -> Vec<String> {
        let Course {
            first,
            last,
            growth,
        } = course;
        let transport = if last.transport < *self.transport.start() {
            self.transport.start()
        } else {
            self.transport.end()
        };
        let (land, industry, without_living, living_kept) = if loses {
            (
                LOSING_LAND,
                LOSING_INDUSTRY,
                LOSING_WITHOUT_LIVING,
                LOSING_LIVING_KEPT,
            )
        } else {
            let land = self.land.min(first.land);
            (land, self.industry, WITHOUT_LIVING, LIVING_KEPT)
        };
        let kept = last.living_standard / first.living_standard;
        let results = [
            ("on the land", last.land, last.land <= land, land),
            (
                "in industry",
                last.industry,
                last.industry >= industry,
                industry,
            ),
            (
                "in transport",
                last.transport,
                loses || self.transport.contains(&last.transport),
                *transport,
            ),
            (
                "without a living",
                last.without_living,
                last.without_living <= without_living,
                without_living,
            ),
            (
                "of its first standard of living",
                kept,
                kept >= living_kept,
                living_kept,
            ),
            (
                "people for each at the start",
                *growth,
                loses || *growth >= self.growth,
                self.growth,
            ),
        ];
        let failed = results.into_iter().filter(|(_, _, is_met, _)| !is_met);
        let country = self.country;
        let named = failed
            .map(|(what, value, _, bound)| format!("{country}: {value:.3} {what}, not {bound:.3}"));
        named.collect()
    }
}

/// Sums over the weeks of a period.
#[derive(Clone, Copy, Default)]
pub struct Sums {
    weeks: f64,
    workers: f64,
    people: f64,
    land: f64,
    industry: f64,
    transport: f64,
    without_living: f64,
    living_standard: f64,
}

impl Sums {
    /// Call it once a week, on any of its days.
    pub fn add_week(&mut self, world: &World, country: CountryId) {
        let (state, defs) = (world.state(), world.defs());
        let ours = |node| state.nodes.owner[node] == Some(country);
        self.weeks += 1.0;
        for pop in state
            .pops
            .node
            .ids()
            .filter(|id| ours(state.pops.node[*id]))
        {
            self.add_pop(world, pop);
        }
        let buildings = &state.buildings;
        for building in buildings.node.ids().filter(|id| ours(buildings.node[*id])) {
            let Some(run) = &buildings.last_run[building] else {
                continue;
            };
            let staff = defs.methods[run.method].workforce.iter();
            let jobs: u32 = staff.map(|staff| staff.workers).sum();
            let hired = f64::from(jobs) * f64::from(run.level) * run.staffing;
            let kind = defs.buildings[buildings.building_type[building]]
                .key
                .as_str();
            if ON_THE_LAND.contains(&kind) {
                self.land += hired;
            } else if !SERVICES.contains(&kind) {
                self.industry += hired;
            }
        }
    }

    pub fn figures(&self) -> Figures {
        Figures {
            land: self.land / self.workers,
            industry: self.industry / self.workers,
            transport: self.transport / self.workers,
            without_living: self.without_living / self.workers,
            living_standard: self.living_standard / self.people,
            people: self.people / self.weeks,
        }
    }

    fn add_pop(&mut self, world: &World, pop: PopId) {
        let (pops, defs) = (&world.state().pops, world.defs());
        let (people, livings) = (pops.size[pop], &pops.livings[pop]);
        if people <= 0.0 {
            return;
        }
        let workers = people * defs.economy.labor.workforce_share;
        self.workers += workers;
        self.people += people;
        self.land += livings.land;
        self.transport += livings.transport;
        self.living_standard += people * world.explain_standard_of_living(pop, None);
        let owners = &defs.economy.population.owners;
        if !owners.contains(&pops.profession[pop]) && !pops.enslaved[pop] {
            self.without_living += (workers - living(world.state(), pop)).max(0.0);
        }
    }
}

/// People under the rule of a country today.
pub fn people(state: &State, country: CountryId) -> f64 {
    let ours = |pop: &PopId| state.nodes.owner[state.pops.node[*pop]] == Some(country);
    let pops = state.pops.node.ids().filter(ours);
    pops.map(|pop| state.pops.size[pop]).sum()
}

/// Serfdom and slavery that are still the law, one for each country and kind.
pub fn in_bondage(world: &World) -> usize {
    let (laws, defs) = (&world.state().countries.laws, world.defs());
    let laws = laws.iter().flat_map(|laws| laws.each());
    let bondage = laws.filter(|law| defs.governance.laws[*law].effect.is_bondage());
    bondage.count()
}

/// Workers of a pop who live on anything.
fn living(state: &State, pop: PopId) -> f64 {
    let livings = &state.pops.livings[pop];
    state.pops.employed[pop]
        + livings.office
        + livings.school
        + livings.army
        + livings.service
        + livings.land
        + livings.transport
        + livings.building
}
