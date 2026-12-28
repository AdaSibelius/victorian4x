//! What the Cabinet reports, and what it leaves out.

use std::collections::BTreeSet;

use defs::{BuildingTypeId, CountryId, Measure, NodeId, Snapshot, WorldCommand};

use super::{campaign, CHANNEL_1836};
use crate::alerts::alerts;
use crate::facts::Facts;

/// Every threshold just barely kept.
fn healthy(measure: Measure) -> Option<f64> {
    match measure {
        Measure::Debt(_) | Measure::CongestionSurcharge(_) => Some(0.0),
        Measure::StandardOfLiving(_) => Some(5.0),
        Measure::Workers(_) | Measure::Materials(_) => Some(1.0),
        Measure::PriceOverBase(..) => Some(0.49),
        _ => None,
    }
}

/// The same figures with one threshold crossed, and the alert that must follow.
fn ill(measure: Measure) -> Option<(f64, &'static str)> {
    match measure {
        Measure::Debt(_) => Some((1.0, "In debt")),
        Measure::CongestionSurcharge(_) => Some((0.01, "Crowded")),
        Measure::StandardOfLiving(_) => Some((4.9, "Hungry")),
        Measure::Workers(_) => Some((0.0, "Idle")),
        Measure::Materials(_) => Some((0.9, "Waits for goods")),
        Measure::PriceOverBase(..) => Some((0.5, "Shortage")),
        _ => None,
    }
}

fn is_ours(facts: Facts<'_>, measure: Measure) -> bool {
    let snapshot = facts.snapshot;
    match measure {
        Measure::Debt(country) => country == CountryId(0),
        Measure::CongestionSurcharge(link) => {
            let def = &facts.defs.scenario.links[link];
            facts.is_ours(def.from) || facts.is_ours(def.to)
        }
        Measure::StandardOfLiving(pop) => facts.is_ours(snapshot.pops[pop].node),
        Measure::Workers(building) => facts.is_ours(snapshot.buildings[building].node),
        Measure::Materials(project) => facts.is_ours(facts.project(project).expect("queued").node),
        Measure::PriceOverBase(node, _) => facts.is_ours(node),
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
    let mut snapshot = campaign(&orders);
    for (measure, figure) in &mut snapshot.figures {
        figure.value = healthy(*measure).unwrap_or(figure.value);
    }
    assert_eq!(reported(&snapshot), []);

    let watched = snapshot.figures.keys().copied();
    let watched: Vec<_> = watched.filter_map(|m| Some((m, ill(m)?))).collect();
    let mut seen = BTreeSet::new();
    for (measure, (value, kind)) in watched {
        // Projects further back in a queue wait for their turn, not for goods.
        let facts = Facts {
            defs: &CHANNEL_1836,
            snapshot: &snapshot,
        };
        if let Measure::Materials(id) = measure {
            if facts.project(id).expect("queued").place > 0 {
                continue;
            }
        }
        let ours = is_ours(facts, measure);
        seen.insert((kind, ours));
        let figure = snapshot.figures.get_mut(&measure).expect("listed above");
        let before = std::mem::replace(&mut figure.value, value);
        let expected = if ours { vec![(kind, measure)] } else { vec![] };
        assert_eq!(reported(&snapshot), expected);
        snapshot
            .figures
            .get_mut(&measure)
            .expect("listed above")
            .value = before;
    }
    assert_eq!(seen.len(), 12, "six kinds, at home and abroad: {seen:?}");
}
