//! The operator's targets for how people make a living from 1836 to 1914 (issue #45, ADR-058).

use std::ops::RangeInclusive;

use defs::{CountryId, Defs};
use sim::State;

/// The bounds for one country, for every seed. Shares are of all its workers, on average over the
/// weeks of a decade.
pub struct Targets {
    /// On a plot, a farm, a plantation, or a logging camp, from 1836 to 1845: at least.
    land_at_first: f64,
    /// The same from 1906 to 1914: at most.
    land_at_last: f64,
    transport_at_first: RangeInclusive<f64>,
    transport_at_last: RangeInclusive<f64>,
}

/// The most people who leave their country in a year, for each of those living there.
const EMIGRANTS: f64 = 0.003;

/// Britain, France, and Prussia.
pub const TARGETS: [Targets; 3] = [
    Targets {
        land_at_first: 0.18,
        land_at_last: 0.33,
        transport_at_first: 0.04..=0.09,
        transport_at_last: 0.025..=0.07,
    },
    Targets {
        land_at_first: 0.28,
        land_at_last: 0.45,
        transport_at_first: 0.03..=0.07,
        transport_at_last: 0.02..=0.09,
    },
    Targets {
        land_at_first: 0.40,
        land_at_last: 0.48,
        transport_at_first: 0.05..=0.11,
        transport_at_last: 0.025..=0.09,
    },
];

const RURAL: [&str; 3] = ["grain_farm", "cotton_plantation", "logging_camp"];

/// Sums over the weeks or months of some years.
#[derive(Clone, Copy, Default)]
pub struct Decade {
    workers: f64,
    on_land: f64,
    transport: f64,
    people: f64,
    emigrants: f64,
}

impl Decade {
    pub fn add_week(&mut self, state: &State, defs: &Defs, country: CountryId) {
        let ours = |node| state.nodes.owner[node] == Some(country);
        let pops = &state.pops;
        for pop in pops.node.ids().filter(|pop| ours(pops.node[*pop])) {
            self.workers += pops.size[pop] * defs.economy.labor.workforce_share;
            self.on_land += pops.livings[pop].land;
            self.transport += pops.livings[pop].transport;
        }
        let buildings = &state.buildings;
        for building in buildings.node.ids().filter(|id| ours(buildings.node[*id])) {
            let kind = &defs.buildings[buildings.building_type[building]].key;
            let run = &buildings.last_run[building];
            let Some(run) = run.as_ref().filter(|_| RURAL.contains(&kind.as_str())) else {
                continue;
            };
            let staff = defs.methods[run.method].workforce.iter();
            let jobs: u32 = staff.map(|staff| staff.workers).sum();
            self.on_land += f64::from(jobs) * f64::from(run.level) * run.staffing;
        }
    }

    /// On the first day of a month, when people moved.
    pub fn add_month(&mut self, state: &State, country: CountryId) {
        let pops = &state.pops;
        let ours = |node| state.nodes.owner[node] == Some(country);
        for pop in pops.node.ids().filter(|pop| ours(pops.node[*pop])) {
            self.people += pops.size[pop];
            self.emigrants += (-pops.census[pop].emigrated).max(0.0);
        }
    }

    fn emigrants_a_year(&self) -> f64 {
        12.0 * self.emigrants / self.people
    }
}

/// What a country missed, with the value it had instead, in the first decade, the last one, and all
/// years between them.
pub fn missed(targets: &Targets, decades: &[Decade; 3]) -> Vec<(&'static str, f64)> {
    let share = |of: fn(&Decade) -> f64| [0, 2].map(|at| of(&decades[at]) / decades[at].workers);
    let land = share(|decade| decade.on_land);
    let transport = share(|decade| decade.transport);
    let emigrants = decades.iter().map(Decade::emigrants_a_year);
    let emigrants = emigrants.fold(0.0, f64::max);
    let results = [
        (
            "on the land until 1845",
            land[0],
            land[0] >= targets.land_at_first,
        ),
        (
            "on the land from 1906",
            land[1],
            land[1] <= targets.land_at_last,
        ),
        (
            "in transport until 1845",
            transport[0],
            targets.transport_at_first.contains(&transport[0]),
        ),
        (
            "in transport from 1906",
            transport[1],
            targets.transport_at_last.contains(&transport[1]),
        ),
        ("emigrants a year", emigrants, emigrants <= EMIGRANTS),
    ];
    let failed = results.into_iter().filter(|(_, _, is_met)| !is_met);
    failed.map(|(what, value, _)| (what, value)).collect()
}
