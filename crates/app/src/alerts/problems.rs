//! All alerts of one kind as one problem, so that a large country has a short list.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use defs::{BuildingTypeId, CountryId, GoodId, Measure, NodeId, Snapshot};

use super::{alerts, Alert};
use crate::facts::numbers::count;
use crate::facts::Facts;
use crate::selection::Subject;
use crate::shell::Screen;

/// What a problem of many places is told by, where that says more than the place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    Good(GoodId),
    Building(BuildingTypeId),
}

impl Part {
    fn of(facts: Facts<'_>, alert: &Alert) -> Option<Self> {
        match alert.measure {
            Measure::PriceOverNormal(_, good) => Some(Self::Good(good)),
            Measure::Workers(id) => {
                Some(Self::Building(facts.snapshot.buildings[id].building_type))
            }
            _ => None,
        }
    }

    pub fn name(self, facts: Facts<'_>) -> &str {
        match self {
            Self::Good(good) => facts.good(good),
            Self::Building(building_type) => &facts.defs.buildings[building_type].name,
        }
    }

    /// How far it goes within this part, in words.
    pub fn extent(self, facts: Facts<'_>, alerts: &[Alert]) -> String {
        let some = alerts.len();
        match self {
            Self::Good(_) => format!("{some} of {} places", facts.our_nodes().count()),
            Self::Building(_) => {
                let buildings = facts.snapshot.buildings.iter();
                let ours = buildings.filter(|row| facts.is_ours(row.node));
                let all = ours.filter(|row| Self::Building(row.building_type) == self);
                format!("{some} of {} buildings", all.count())
            }
        }
    }
}

pub struct Problem {
    pub kind: &'static str,
    /// The worst first. Those of one part stand together, and first those of the part with the
    /// most of them.
    pub alerts: Vec<Alert>,
    /// How far it goes, in words.
    pub extent: String,
}

impl Problem {
    pub fn is_diplomatic(&self) -> bool {
        self.alerts[0].screen == Screen::Diplomacy
    }

    /// The alerts part by part. Nothing if this kind has no parts.
    pub fn parts<'a>(&'a self, facts: Facts<'a>) -> impl Iterator<Item = (Part, &'a [Alert])> {
        let same = move |a: &Alert, b: &Alert| Part::of(facts, a) == Part::of(facts, b);
        let parts = self.alerts.chunk_by(same);
        parts.filter_map(move |alerts| Some((Part::of(facts, &alerts[0])?, alerts)))
    }
}

type Key = (usize, u64, usize, Option<CountryId>);
static CACHE: Mutex<Option<(Key, Arc<[Problem]>)>> = Mutex::new(None);

/// The most pressing kind first. On large maps, worked out once for each snapshot.
pub fn problems(facts: Facts<'_>) -> Arc<[Problem]> {
    if facts.defs.scenario.nodes.len() <= 200 {
        return group(facts);
    }
    let snapshot = facts.snapshot;
    let key = (
        std::ptr::from_ref::<Snapshot>(snapshot) as usize,
        snapshot.days_elapsed,
        snapshot.figures.len(),
        facts.player(),
    );
    // Whoever panicked with the lock has left a complete entry or none.
    let mut cache = CACHE.lock().unwrap_or_else(|broken| broken.into_inner());
    match &*cache {
        Some((known, found)) if *known == key => Arc::clone(found),
        _ => {
            let found = group(facts);
            *cache = Some((key, Arc::clone(&found)));
            found
        }
    }
}

fn group(facts: Facts<'_>) -> Arc<[Problem]> {
    let mut kinds: Vec<(&'static str, Vec<Alert>)> = Vec::new();
    for alert in alerts(facts) {
        match kinds.iter_mut().find(|(kind, _)| *kind == alert.kind) {
            Some((_, alerts)) => alerts.push(alert),
            None => kinds.push((alert.kind, vec![alert])),
        }
    }
    let problems = kinds.into_iter().map(|(kind, alerts)| Problem {
        kind,
        extent: extent(facts, &alerts),
        alerts: worst_first(facts, alerts),
    });
    problems.collect()
}

fn worst_first(facts: Facts<'_>, alerts: Vec<Alert>) -> Vec<Alert> {
    let mut spread: BTreeMap<Option<Part>, usize> = BTreeMap::new();
    for alert in &alerts {
        *spread.entry(Part::of(facts, alert)).or_default() += 1;
    }
    let keyed = alerts.into_iter().map(|alert| {
        let part = Part::of(facts, &alert);
        (
            (Reverse(spread[&part]), part),
            gravity(facts, &alert),
            alert,
        )
    });
    let mut keyed: Vec<_> = keyed.collect();
    // Stable, so equal ones stay in the order of the map.
    keyed.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.total_cmp(&a.1)));
    keyed.into_iter().map(|(.., alert)| alert).collect()
}

/// The more, the worse. Hunger and idleness by how much they concern, since a dozen people a
/// little hungrier matter less than a city.
fn gravity(facts: Facts<'_>, alert: &Alert) -> f64 {
    if let Some(size) = alert.size() {
        return facts.value(size).unwrap_or(0.0);
    }
    match alert.measure {
        // The less has arrived, and the sooner an offer lapses, the worse.
        Measure::Materials(_) | Measure::TreatyDays(_) | Measure::PlayDays(_) => -alert.value,
        _ => alert.value,
    }
}

fn extent(facts: Facts<'_>, alerts: &[Alert]) -> String {
    let snapshot = facts.snapshot;
    let some = alerts.len();
    match alerts[0].measure {
        Measure::PriceOverNormal(..) => {
            let goods = alerts.iter().map(|alert| Part::of(facts, alert));
            amount(goods.collect::<BTreeSet<_>>().len(), ["good", "goods"])
        }
        Measure::Workers(_) => {
            let buildings = snapshot.buildings.iter();
            let ours = buildings.filter(|row| facts.is_ours(row.node)).count();
            format!("{} of {} buildings", count(some as f64), count(ours as f64))
        }
        Measure::StandardOfLiving(_) => {
            let (mut hungry, mut places) = (0.0, BTreeSet::<NodeId>::new());
            for alert in alerts {
                if let Subject::Pop(pop) = Subject::of(alert.measure) {
                    hungry += facts.value(Measure::PopSize(pop)).unwrap_or(0.0);
                    places.insert(snapshot.pops[pop].node);
                }
            }
            let ours = facts.player().map(Measure::Population);
            let ours = ours.and_then(|people| facts.value(people)).unwrap_or(0.0);
            let share = 100.0 * hungry / ours.max(1.0);
            let places = amount(places.len(), ["place", "places"]);
            format!("{} people ({share:.0}%) in {places}", count(hungry))
        }
        measure => amount(some, nouns(measure)),
    }
}

fn amount(some: usize, [one, more]: [&str; 2]) -> String {
    let noun = if some == 1 { one } else { more };
    format!("{} {noun}", count(some as f64))
}

/// What an alert is about, one of them and several.
fn nouns(measure: Measure) -> [&'static str; 2] {
    match Subject::of(measure) {
        Subject::Project(_) => ["project", "projects"],
        Subject::Link(_) => ["link", "links"],
        Subject::Treaty(_) => ["offer", "offers"],
        Subject::Front(_) => ["front", "fronts"],
        Subject::War(_) => ["conflict", "conflicts"],
        _ => ["country", "countries"],
    }
}
