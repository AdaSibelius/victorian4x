//! Problems of the player's country that the Cabinet should hear about.

mod problems;
mod watch;

use defs::{CountryId, CrisisMeasure, LinkId, Measure, Mission, NodeId, TreatyPhase};

use crate::facts::Facts;
use crate::shell::Screen;

pub use problems::{problems, Part, Problem};
pub use watch::{Change, ProblemLog};

/// Below half of its basic needs, a pop that buys no luxuries has fewer points than this.
pub const HUNGRY: f64 = 5.0;
/// With fewer workers than this, a building stands idle.
pub const IDLE: f64 = 0.5;
/// The first market. Nobody works before it.
pub const FIRST_WORKDAY: u64 = 7;
/// Years of revenue. Interest then takes about a sixth of all that comes in.
const DEEP_IN_DEBT: f64 = 4.0;
/// Two thirds of the largest rise that a shortage can cause (ADR-006).
pub const DEAR: f64 = 0.5;

#[derive(Clone)]
pub struct Alert {
    pub kind: &'static str,
    /// The number that shows the problem.
    pub measure: Measure,
    pub value: f64,
    /// Where to do something about it.
    pub screen: Screen,
}

impl Alert {
    /// How much of the country it is about: people, or levels of a building.
    pub fn size(&self) -> Option<Measure> {
        match self.measure {
            Measure::StandardOfLiving(pop) => Some(Measure::PopSize(pop)),
            Measure::Workers(building) => Some(Measure::BuildingLevel(building)),
            _ => None,
        }
    }
}

/// One for each problem in each place, the most pressing kind first.
pub fn alerts(facts: Facts<'_>) -> Vec<Alert> {
    let Some(player) = facts.player() else {
        return Vec::new();
    };
    let snapshot = facts.snapshot;
    let ours = |node: NodeId| facts.is_ours(node);
    let mut found = Vec::new();
    let mut check = |kind, screen, measure, is_problem: fn(f64) -> bool| {
        if let Some(value) = facts.value(measure).filter(|value| is_problem(*value)) {
            found.push(Alert {
                kind,
                measure,
                value,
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
    if snapshot.days_elapsed >= FIRST_WORKDAY {
        let buildings = snapshot.buildings.ids();
        for id in buildings.filter(|id| ours(snapshot.buildings[*id].node)) {
            let workers = Measure::Workers(id);
            check("Idle", Screen::Production, workers, |people| people < IDLE);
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
    for node in facts.our_nodes() {
        let rises = facts.markets_at(node, Measure::PriceOverNormal);
        let short = rises.filter(|(_, share)| *share >= DEAR);
        found.extend(short.map(|(good, value)| Alert {
            kind: "Shortage",
            measure: Measure::PriceOverNormal(node, good),
            value,
            screen: Screen::Markets,
        }));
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
    let wars = snapshot.wars.ids();
    for war in wars.filter(|war| facts.is_called(*war, player)) {
        report("Called to arms", Measure::PlayDays(war), |_| true);
    }
    if let Some((war, side)) = facts.conflict_of(player) {
        let answer_days = Measure::Crisis(CrisisMeasure::AnswerDays { war });
        if snapshot.wars[war].asked.contains(&player) {
            report("Deal at our cost", answer_days, |_| true);
        }
        let offer = Measure::Crisis(CrisisMeasure::Offer {
            war,
            leader: facts.leader(war, side),
        });
        report("Deal offered", offer, |_| true);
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
