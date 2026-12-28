//! Problems of the player's country that the Cabinet should hear about.

use defs::{Measure, NodeId};

use crate::facts::Facts;
use crate::shell::Screen;

/// Below half of its basic needs, a pop that buys no luxuries has fewer points than this.
const HUNGRY: f64 = 5.0;
/// Two thirds of the largest rise that a shortage can cause (ADR-006).
const DEAR: f64 = 0.5;

pub struct Alert {
    pub kind: &'static str,
    /// The number that shows the problem.
    pub measure: Measure,
    /// Where to do something about it.
    pub screen: Screen,
}

/// The most pressing kind first.
pub fn alerts(facts: Facts<'_>) -> Vec<Alert> {
    let Some(player) = facts.player() else {
        return Vec::new();
    };
    let snapshot = facts.snapshot;
    let ours = |node: NodeId| facts.is_ours(node);
    let mut found = Vec::new();
    let mut check = |kind, screen, measure, is_problem: fn(f64) -> bool| {
        if facts.value(measure).is_some_and(is_problem) {
            found.push(Alert {
                kind,
                measure,
                screen,
            });
        }
    };

    let debt = Measure::Debt(player);
    check("In debt", Screen::Treasury, debt, |pounds| pounds > 0.0);
    for id in snapshot
        .pops
        .ids()
        .filter(|id| ours(snapshot.pops[*id].node))
    {
        let life = Measure::StandardOfLiving(id);
        check("Hungry", Screen::Population, life, |points| points < HUNGRY);
    }
    // Nobody works before the first market.
    if snapshot.days_elapsed >= 7 {
        let buildings = snapshot.buildings.ids();
        for id in buildings.filter(|id| ours(snapshot.buildings[*id].node)) {
            let workers = Measure::Workers(id);
            check("Idle", Screen::Production, workers, |people| people < 0.5);
        }
    }
    let first = snapshot
        .projects
        .iter()
        .filter(|project| project.place == 0);
    for project in first.filter(|project| ours(project.node)) {
        let goods = Measure::Materials(project.id);
        check("Waits for goods", Screen::Production, goods, |share| {
            share < 0.999
        });
    }
    for id in snapshot.links.ids() {
        let def = &facts.defs.scenario.links[id];
        if ours(def.from) || ours(def.to) {
            let surcharge = Measure::CongestionSurcharge(id);
            check("Crowded", Screen::Logistics, surcharge, |pounds| {
                pounds > 0.0
            });
        }
    }
    for row in snapshot.markets.iter().filter(|row| ours(row.node)) {
        let price = Measure::PriceOverBase(row.node, row.good);
        check("Shortage", Screen::Markets, price, |share| share >= DEAR);
    }
    found
}
