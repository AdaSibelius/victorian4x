//! What the Cabinet reports, and what it leaves out.

use std::collections::BTreeSet;
use std::sync::Arc;

use defs::{BuildingTypeId, CountryId, Measure, NodeId, Snapshot, WorldCommand};
use sim::World;

use super::{watched, CHANNEL_1836, QUIET_1836};
use crate::alerts::alerts;
use crate::facts::Facts;

/// Every threshold just barely kept.
fn healthy(measure: Measure) -> Option<f64> {
    match measure {
        Measure::DebtYears(_) => Some(4.0),
        Measure::CongestionSurcharge(_) => Some(0.0),
        Measure::StandardOfLiving(_) => Some(5.0),
        Measure::Workers(_) | Measure::Materials(_) => Some(1.0),
        Measure::PriceOverNormal(..) => Some(0.49),
        Measure::Threat { .. } => Some(-0.1),
        _ => None,
    }
}

/// The same figures with one threshold crossed, and the alert that must follow.
fn ill(measure: Measure) -> Option<(f64, &'static str)> {
    match measure {
        Measure::DebtYears(_) => Some((4.1, "Deep in debt")),
        Measure::CongestionSurcharge(_) => Some((0.01, "Crowded")),
        Measure::StandardOfLiving(_) => Some((4.9, "Hungry")),
        Measure::Workers(_) => Some((0.0, "Idle")),
        Measure::Materials(_) => Some((0.9, "Waits for goods")),
        Measure::PriceOverNormal(..) => Some((0.5, "Shortage")),
        Measure::Threat { .. } => Some((0.0, "Threat")),
        _ => None,
    }
}

fn is_ours(facts: Facts<'_>, measure: Measure) -> bool {
    let snapshot = facts.snapshot;
    match measure {
        Measure::DebtYears(country) => country == CountryId(0),
        Measure::CongestionSurcharge(link) => {
            let def = &facts.defs.scenario.links[link];
            facts.is_ours(def.from) || facts.is_ours(def.to)
        }
        Measure::StandardOfLiving(pop) => facts.is_ours(snapshot.pops[pop].node),
        Measure::Workers(building) => facts.is_ours(snapshot.buildings[building].node),
        Measure::Materials(project) => facts.is_ours(facts.project(project).expect("queued").node),
        Measure::PriceOverNormal(node, _) => facts.is_ours(node),
        Measure::Threat { target, .. } => target == CountryId(0),
        _ => false,
    }
}

fn reported(snapshot: &Snapshot) -> Vec<(&'static str, Measure)> {
    let defs = &CHANNEL_1836;
    let found = alerts(Facts { defs, snapshot });
    found
        .iter()
        .map(|alert| (alert.kind, alert.measure))
        .collect()
}

#[test]
fn each_problem_at_home_is_reported_and_none_abroad() {
    // Enough levels that some are still being built after twenty weeks, at home and in France.
    let capital = |country: CountryId| CHANNEL_1836.scenario.countries[country].capital;
    let build = |country: CountryId, node: NodeId| WorldCommand::Build {
        country,
        node,
        building: BuildingTypeId(0),
    };
    let orders: Vec<_> = [CountryId(0), CountryId(1)]
        .into_iter()
        .flat_map(|country| vec![build(country, capital(country)); 6])
        .collect();
    // Rivals who act would send offers of their own.
    let mut world = World::new(Arc::clone(&QUIET_1836), 42);
    for order in orders {
        world.submit(order).expect("the order is valid");
    }
    let mut snapshot = watched(world, 140);
    for (measure, figure) in &mut snapshot.figures {
        figure.value = healthy(*measure).unwrap_or(figure.value);
    }
    assert_eq!(reported(&snapshot), []);

    let watched = snapshot.figures.keys().copied();
    let watched: Vec<_> = watched.filter_map(|m| Some((m, ill(m)?))).collect();
    let mut seen = BTreeSet::new();
    for (measure, (value, kind)) in watched {
        let facts = Facts {
            defs: &CHANNEL_1836,
            snapshot: &snapshot,
        };
        // Projects further back in a queue wait for their turn, not for goods.
        let waits_its_turn = match measure {
            Measure::Materials(id) => facts.project(id).expect("queued").place > 0,
            _ => false,
        };
        let ours = is_ours(facts, measure);
        seen.insert((kind, ours, waits_its_turn));
        let figure = snapshot.figures.get_mut(&measure).expect("listed above");
        let before = std::mem::replace(&mut figure.value, value);
        let expected = if ours && !waits_its_turn {
            vec![(kind, measure)]
        } else {
            vec![]
        };
        assert_eq!(reported(&snapshot), expected);
        snapshot
            .figures
            .get_mut(&measure)
            .expect("listed above")
            .value = before;
    }
    // Seven kinds, at home and abroad, and projects further back at home and abroad.
    assert_eq!(seen.len(), 16, "{seen:?}");
}

#[test]
fn nobody_is_called_idle_before_the_first_market() {
    let snapshot = watched(World::new(Arc::clone(&CHANNEL_1836), 42), 6);
    let facts = Facts {
        defs: &CHANNEL_1836,
        snapshot: &snapshot,
    };
    let ours = snapshot.buildings.ids();
    let mut ours = ours.filter(|id| facts.is_ours(snapshot.buildings[*id].node));
    assert!(ours.any(|id| facts.value(Measure::Workers(id)) == Some(0.0)));
    let found = reported(&snapshot);
    assert!(found.iter().all(|(kind, _)| *kind != "Idle"), "{found:?}");
}
