//! Great Power first-decade target sampling and assertions for the full 1836 Earth map (#17).

use defs::{CountryId, Defs, PopId, Posting};
use sim::{State, World};

const RURAL_BUILDINGS: [&str; 12] = [
    "grain_farm",
    "rice_paddy",
    "cotton_plantation",
    "logging_camp",
    "livestock_ranch",
    "sugar_plantation",
    "tea_estate",
    "coffee_plantation",
    "tobacco_plantation",
    "silk_plantation",
    "flax_hemp_farm",
    "dye_plantation",
];

/// (key, max_without_living, min_needs_met, min_on_land)
pub const GREAT_POWERS: [(&str, f64, f64, f64); 8] = [
    ("britain", 0.12, 0.60, 0.18),
    ("france", 0.10, 0.60, 0.35),
    ("prussia", 0.10, 0.60, 0.40),
    ("austria", 0.10, 0.60, 0.45),
    ("russia", 0.10, 0.60, 0.60),
    ("ottoman_empire", 0.10, 0.60, 0.60),
    ("united_states", 0.12, 0.60, 0.45),
    ("qing_china", 0.10, 0.60, 0.60),
];

#[derive(Clone, Copy, Default)]
pub struct Acc {
    pub weeks: f64,
    pub workers: f64,
    pub without_living: f64,
    pub people: f64,
    pub fed: f64,
    pub on_land: f64,
    pub transport: f64,
    pub treasury_weeks: f64,
    pub debt_years: f64,
    pub interest: f64,
    pub revenue: f64,
    pub prices: f64,
    pub emigrants: f64,
    pub month_people: f64,
}

pub fn resolve_great_powers(defs: &Defs) -> Vec<CountryId> {
    GREAT_POWERS
        .iter()
        .map(|&(key, ..)| {
            defs.scenario
                .countries
                .ids()
                .find(|&id| defs.scenario.countries[id].key == key)
                .expect(key)
        })
        .collect()
}

pub fn sample_month(state: &State, gps: &[CountryId], acc: &mut [Acc]) {
    for pop in state.pops.node.ids() {
        if let Some(owner) = state.nodes.owner[state.pops.node[pop]] {
            if let Some(slot) = gps.iter().position(|&c| c == owner) {
                acc[slot].month_people += state.pops.size[pop];
                acc[slot].emigrants += (-state.pops.census[pop].emigrated).max(0.0);
            }
        }
    }
}

pub fn sample_week(world: &World, defs: &Defs, gps: &[CountryId], acc: &mut [Acc]) {
    let state = world.state();
    let mut slot_of = vec![None; defs.scenario.countries.len()];
    for (slot, &c) in gps.iter().enumerate() {
        slot_of[c.0 as usize] = Some(slot);
    }
    for pop in state.pops.node.ids() {
        let Some(slot) =
            state.nodes.owner[state.pops.node[pop]].and_then(|c| slot_of[c.0 as usize])
        else {
            continue;
        };
        let a = &mut acc[slot];
        let people = state.pops.size[pop];
        a.people += people;
        a.fed += people * needs_met(state, defs, pop);
        let workers = people * defs.economy.labor.workforce_share;
        let liv = &state.pops.livings[pop];
        a.on_land += liv.land;
        a.transport += liv.transport;
        if !defs
            .economy
            .population
            .owners
            .contains(&state.pops.profession[pop])
        {
            let living = state.pops.employed[pop]
                + liv.office
                + liv.army
                + liv.service
                + liv.land
                + liv.transport
                + liv.building;
            a.workers += workers;
            a.without_living += (workers - living).max(0.0);
        }
    }
    for b in state.buildings.node.ids() {
        let Some(slot) =
            state.nodes.owner[state.buildings.node[b]].and_then(|c| slot_of[c.0 as usize])
        else {
            continue;
        };
        let kind = defs.buildings[state.buildings.building_type[b]]
            .key
            .as_str();
        if let Some(run) = state.buildings.last_run[b]
            .as_ref()
            .filter(|_| RURAL_BUILDINGS.contains(&kind))
        {
            let jobs: u32 = defs.methods[run.method]
                .workforce
                .iter()
                .map(|s| s.workers)
                .sum();
            acc[slot].on_land += f64::from(jobs) * f64::from(run.level) * run.staffing;
        }
    }
    for (slot, &c) in gps.iter().enumerate() {
        let a = &mut acc[slot];
        a.weeks += 1.0;
        let avg = state.countries.averages[c];
        a.treasury_weeks += state.countries.treasury[c] / avg.regular_spending.max(1.0);
        a.debt_years += world.explain_debt_years(c, None);
        a.interest -= state.countries.ledger[c].posted[Posting::Interest as usize];
        a.revenue += avg.revenue;
        a.prices += world.explain_prices_paid(c, None);
    }
}

/// The most weeks of regular spending that a treasury may hold on average. The United States start
/// without debts and with 49, and spend them slowly (issue #89, ADR-094).
fn most_in_treasury(key: &str) -> f64 {
    if key == "united_states" {
        40.0
    } else {
        30.0
    }
}

pub fn assert_targets(seed: u64, acc: &[Acc]) {
    let mut missed = Vec::new();
    for (slot, &(key, max_nl, min_fed, min_land)) in GREAT_POWERS.iter().enumerate() {
        let a = &acc[slot];
        let nl = a.without_living / a.workers;
        let fed = a.fed / a.people;
        let land = a.on_land / a.workers;
        let tr = a.transport / a.workers;
        let emig = 12.0 * a.emigrants / a.month_people.max(1.0);
        let tw = a.treasury_weeks / a.weeks;
        let debt = a.debt_years / a.weeks;
        let intr = a.interest / a.revenue.max(1.0);
        let px = a.prices / a.weeks;
        println!(
            "seed {seed} {key:14}: nl={nl:.3} fed={fed:.3} land={land:.3} tr={tr:.3} emig={emig:.4} tw={tw:.1} debt={debt:.2} intr={intr:.3} px={px:.3}"
        );
        for (ok, msg) in [
            (nl <= max_nl, format!("{key}: no_living {nl:.3} > {max_nl}")),
            (
                fed >= min_fed,
                format!("{key}: needs_met {fed:.3} < {min_fed}"),
            ),
            (
                land >= min_land,
                format!("{key}: on_land {land:.3} < {min_land}"),
            ),
            (
                (0.005..=0.15).contains(&tr),
                format!("{key}: transport {tr:.3}"),
            ),
            (emig <= 0.003, format!("{key}: emigrants {emig:.4}")),
            (
                (3.0..=most_in_treasury(key)).contains(&tw),
                format!("{key}: treasury_weeks {tw:.2}"),
            ),
            (debt <= 2.0, format!("{key}: debt_years {debt:.2}")),
            (intr <= 0.12, format!("{key}: interest {intr:.3}")),
            (
                (0.50..=1.25).contains(&px),
                format!("{key}: prices {px:.3}"),
            ),
        ] {
            if !ok {
                missed.push(msg);
            }
        }
    }
    assert!(missed.is_empty(), "seed {seed}: {}", missed.join("; "));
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
