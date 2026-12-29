//! Military figures: yards, saved designs, formations, and national readiness.

use defs::{Cause, CountryId, DesignStat, Figure, Measure, Term};
use sim::{explain_design, Overview};

use crate::figures::Detail;

const CORE_STATS: [DesignStat; 9] = [
    DesignStat::Load,
    DesignStat::Displacement,
    DesignStat::Speed,
    DesignStat::CoalBurn,
    DesignStat::Bunkers,
    DesignStat::Range,
    DesignStat::Armor,
    DesignStat::Firepower,
    DesignStat::Soldiers,
];

pub(crate) fn measures(world: &Overview, all: &mut Vec<Measure>) {
    let (state, defs) = (world.state(), world.defs());
    for building in state.buildings.node.ids() {
        let kind = state.buildings.building_type[building];
        if defs.military.yards.iter().any(|y| y.building == kind) {
            all.push(Measure::YardWork(building));
        }
    }
    for queue in state.forces.yards.values() {
        for order in queue {
            all.extend([Measure::Progress(order.id), Measure::Materials(order.id)]);
        }
    }
    for design in state.forces.designs.country.ids() {
        let parts = &state.forces.designs.parts[design];
        for stat in CORE_STATS {
            all.push(Measure::DesignStat(design, stat));
        }
        for good in defs.goods.ids() {
            let stat = DesignStat::Cost(good);
            if explain_design(defs, parts, stat, None) > 0.0 {
                all.push(Measure::DesignStat(design, stat));
            }
        }
    }
    let formations = &state.forces.formations;
    for formation in formations.node.ids() {
        all.extend([Measure::Readiness(formation), Measure::Range(formation)]);
        let parts = &state.forces.designs.parts[formations.design[formation]];
        let has_bunkers = explain_design(defs, parts, DesignStat::Bunkers, None) > 0.0;
        for good in defs.goods.ids() {
            let is_fuel = defs.military.ships.fuel == Some(good) && has_bunkers;
            if is_fuel || world.explain_upkeep(formation, good, None) > 0.0 {
                all.extend([
                    Measure::Upkeep(formation, good),
                    Measure::Stores(formation, good),
                ]);
            }
        }
    }
    for country in state.countries.treasury.ids() {
        if formations.country.contains(&country) {
            all.push(Measure::NationalReadiness(country));
        }
    }
}

pub(crate) fn figure(world: &Overview, measure: Measure, detail: Detail) -> Option<Figure> {
    let mut terms = Vec::new();
    let out = (detail == Detail::Terms).then_some(&mut terms);
    let value = match measure {
        Measure::YardWork(building) => world.explain_yard_work(building, out),
        Measure::DesignStat(design, stat) => {
            let parts = &world.state().forces.designs.parts[design];
            explain_design(world.defs(), parts, stat, out)
        }
        Measure::Readiness(formation) => world.explain_readiness(formation, out),
        Measure::NationalReadiness(country) => national_readiness(world, country, &mut terms),
        Measure::Upkeep(formation, good) => world.explain_upkeep(formation, good, out),
        Measure::Stores(formation, good) => world.explain_stores(formation, good, out),
        Measure::Range(formation) => world.explain_range(formation, out),
        _ => return None,
    };
    Some(Figure { value, terms })
}

fn national_readiness(world: &Overview, country: CountryId, terms: &mut Vec<Term>) -> f64 {
    let formations = &world.state().forces.formations;
    let ours: Vec<_> = formations
        .country
        .ids()
        .filter(|id| formations.country[*id] == country)
        .collect();
    if ours.is_empty() {
        return 0.0;
    }
    let weight = 1.0 / ours.len() as f64;
    let mut total = 0.0;
    for id in ours {
        let readiness = world.explain_readiness(id, None);
        let amount = readiness * weight;
        terms.push(Term {
            cause: Cause::Formation(id),
            factor: Some(weight),
            amount,
        });
        total += amount;
    }
    total
}
