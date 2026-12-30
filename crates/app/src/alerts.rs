//! Problems of the player's country that the Cabinet should hear about.

use std::sync::Mutex;

use defs::{CountryId, LinkId, Measure, Mission, NodeId, TreatyPhase};

use crate::facts::Facts;
use crate::shell::Screen;

/// Below half of its basic needs, a pop that buys no luxuries has fewer points than this.
const HUNGRY: f64 = 5.0;
/// Years of revenue. Interest then takes about a sixth of all that comes in.
const DEEP_IN_DEBT: f64 = 4.0;
/// Two thirds of the largest rise that a shortage can cause (ADR-006).
const DEAR: f64 = 0.5;

#[derive(Clone)]
pub struct Alert {
    pub kind: &'static str,
    /// The number that shows the problem.
    pub measure: Measure,
    /// Where to do something about it.
    pub screen: Screen,
}

impl Alert {
    pub fn is_diplomatic(&self) -> bool {
        self.screen == Screen::Diplomacy
    }
}

type CacheKey = (usize, u64, usize, Option<CountryId>);
static ALERT_CACHE: Mutex<Option<(CacheKey, Vec<Alert>)>> = Mutex::new(None);

/// The most pressing kind first, cached per immutable snapshot on large maps.
pub fn alerts(facts: Facts<'_>) -> Vec<Alert> {
    if facts.defs.scenario.nodes.len() <= 200 {
        return compute_alerts(facts);
    }
    let key = (
        facts.snapshot as *const defs::Snapshot as usize,
        facts.snapshot.days_elapsed,
        facts.snapshot.figures.len(),
        facts.player(),
    );
    if let Ok(guard) = ALERT_CACHE.lock() {
        if let Some((cached, ref list)) = *guard {
            if cached == key {
                return list.clone();
            }
        }
    }
    let list = compute_alerts(facts);
    if let Ok(mut guard) = ALERT_CACHE.lock() {
        *guard = Some((key, list.clone()));
    }
    list
}

fn compute_alerts(facts: Facts<'_>) -> Vec<Alert> {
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

    diplomatic(facts, player, &mut check);
    let debt = Measure::DebtYears(player);
    check("Deep in debt", Screen::Treasury, debt, |years| {
        years > DEEP_IN_DEBT
    });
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
        let price = Measure::PriceOverNormal(row.node, row.good);
        check("Shortage", Screen::Markets, price, |share| share >= DEAR);
    }
    found
}

/// What other countries want from the player, or do to it.
fn diplomatic(
    facts: Facts<'_>,
    player: CountryId,
    check: &mut impl FnMut(&'static str, Screen, Measure, fn(f64) -> bool),
) {
    let snapshot = facts.snapshot;
    let mut report = |kind, measure, is_problem| {
        check(kind, Screen::Diplomacy, measure, is_problem);
    };
    if let Some((war, side)) = facts.conflict_of(player) {
        if side == 1 {
            report("Ultimatum", Measure::PlayDays(war), |_| true);
        }
        report(
            "Peace offer",
            Measure::OfferAcceptance { war, side },
            |_| true,
        );
        let lost = |node: &NodeId| facts.is_ours(*node);
        if snapshot.occupied.keys().any(lost) {
            report("Land lost", Measure::WarScore { war, side }, |_| true);
        }
        let enemy = 1 - side;
        for front in snapshot.fronts.ids() {
            if snapshot.fronts[front].war == war {
                let attack = Measure::FrontAttack { front, side: enemy };
                report("Under attack", attack, |power| power > 0.0);
            }
        }
        let patrols = |lane: LinkId| {
            let enemies = &snapshot.wars[war].sides[enemy].members;
            let mut fleets = snapshot.formations.iter();
            fleets.any(|row| {
                row.mission == Some(Mission::SeaLane(lane)) && enemies.contains(&row.country)
            })
        };
        for lane in snapshot.links.ids() {
            let def = &facts.defs.scenario.links[lane];
            if (facts.is_ours(def.from) || facts.is_ours(def.to)) && patrols(lane) {
                report("Blockaded", Measure::Blockade(lane), |share| share > 0.0);
            }
        }
    } else {
        for country in facts.rivals() {
            let target = player;
            let threat = Measure::Threat { country, target };
            report("Threat", threat, |points| points >= 0.0);
        }
    }
    for treaty in snapshot.treaties.ids() {
        let row = &snapshot.treaties[treaty];
        if row.countries[1] == player && matches!(row.phase, TreatyPhase::Proposed { .. }) {
            report("Treaty offer", Measure::TreatyDays(treaty), |_| true);
        }
    }
}
