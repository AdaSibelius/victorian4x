//! The Military Supply / Fronts lens: forces and arms at nodes, front lines, and closed sea lanes.

use defs::{FrontId, LinkId, Measure, Mission};
use egui::Color32;

use super::colors::country_color;
use super::lenses::{node_has_building, NodeMeta, NodeVisual};
use super::link_lenses::{LinkVisual, StrokeKind, MIDDLE};
use crate::facts::numbers::rounded;
use crate::facts::Facts;
use crate::selection::Subject;

pub const FRONT: Color32 = Color32::from_rgb(232, 98, 84);
pub const CLOSED: Color32 = Color32::from_rgb(244, 160, 80);
const SEA: Color32 = Color32::from_rgb(92, 162, 220);
const LAND: Color32 = Color32::from_rgb(76, 86, 100);
const FORCES: Color32 = Color32::from_rgb(110, 178, 140);
const WORKS: Color32 = Color32::from_rgb(92, 152, 186);
const EMPTY: Color32 = Color32::from_rgb(56, 64, 76);

/// A badge at the very end of a link would cover the name of the node there.
const NEAREST_TO_NODE: f32 = 0.18;

pub(super) const LEGEND: [(Color32, &str); 6] = [
    (FRONT, "Front, % of the way to the enemy's place"),
    (CLOSED, "Sea lane closed by a blockade"),
    (SEA, "Open sea lane"),
    (FORCES, "Fleets or armies"),
    (WORKS, "Arsenal, shipyard, or port"),
    (EMPTY, "Nothing military"),
];

pub(super) fn status(facts: Facts<'_>) -> String {
    let snapshot = facts.snapshot;
    let fronts = snapshot.fronts.iter().filter(|front| front.open).count();
    let closed = super::lens_cache::closed_sea_lanes_count(facts);
    if fronts + closed == 0 {
        return "No active fronts or blockades".to_owned();
    }
    let (fronts, closed) = (counted(fronts, "front"), counted(closed, "closed sea lane"));
    format!("{fronts}, {closed}")
}

fn counted(count: usize, name: &str) -> String {
    let plural = if count == 1 { "" } else { "s" };
    format!("{count} {name}{plural}")
}

fn blockade(facts: Facts<'_>, lane: LinkId) -> f64 {
    if facts.snapshot.wars.is_empty() && facts.defs.scenario.nodes.len() > 200 {
        return 0.0;
    }
    facts.value(Measure::Blockade(lane)).unwrap_or(0.0)
}

fn front_on(facts: Facts<'_>, link: LinkId) -> Option<FrontId> {
    let fronts = &facts.snapshot.fronts;
    if fronts.is_empty() {
        return None;
    }
    let mut ids = fronts.ids();
    ids.find(|id| fronts[*id].open && fronts[*id].link == link)
}

pub(super) fn link(facts: Facts<'_>, link: LinkId, style: StrokeKind) -> LinkVisual {
    let def = &facts.defs.scenario.links[link];
    let sea = facts.defs.link_modes[def.mode].sea;
    let closed = blockade(facts, link);
    if let Some(front) = front_on(facts, link) {
        let measure = Measure::FrontPosition(front);
        let position = facts.value(measure).unwrap_or(0.0);
        let mut badge = rounded(measure, position);
        if closed > 0.0 {
            let closed_text = format!("Closed {}", rounded(Measure::Blockade(link), closed));
            badge = format!("{badge} · {closed_text}");
        }
        return LinkVisual {
            color: FRONT,
            width: 3.8,
            style,
            badge: Some(badge),
            badge_at: line_at(position, facts.snapshot.fronts[front].ends[0] == def.from),
            click_target: measure.into(),
            tooltip_measure: Some(measure),
        };
    }
    let patrolled = || {
        let mut forces = facts.snapshot.formations.iter();
        forces.any(|row| row.mission == Some(Mission::SeaLane(link)))
    };
    let (color, badge, measure) = if closed > 0.0 {
        let closed_text = format!("Closed {}", rounded(Measure::Blockade(link), closed));
        (CLOSED, Some(closed_text), Measure::Blockade(link))
    } else {
        let badge = (sea && patrolled()).then(|| "Patrol".to_owned());
        (
            if sea { SEA } else { LAND },
            badge,
            Measure::LinkCapacity(link),
        )
    };
    LinkVisual {
        color,
        width: if sea { 2.4 } else { 1.4 },
        style,
        badge,
        badge_at: MIDDLE,
        click_target: if closed > 0.0 {
            measure.into()
        } else {
            Subject::Link(link).into()
        },
        tooltip_measure: Some(measure),
    }
}

/// Where a front line stands on its link: next to the first node of the front at −1, next to the
/// second one at 1.
fn line_at(position: f64, same_direction: bool) -> f32 {
    let position = if position.is_finite() { position } else { 0.0 };
    let along = ((position.clamp(-1.0, 1.0) + 1.0) / 2.0) as f32;
    let along = if same_direction { along } else { 1.0 - along };
    NEAREST_TO_NODE + (1.0 - 2.0 * NEAREST_TO_NODE) * along
}

pub(super) fn node(facts: Facts<'_>, meta: NodeMeta) -> NodeVisual {
    let snapshot = facts.snapshot;
    let occupier = snapshot.occupied.get(&meta.node);
    let mut tags: Vec<String> = occupier
        .map(|country| format!("Held by {}", facts.country(*country)))
        .into_iter()
        .collect();
    let forces: Vec<_> = if snapshot.formations.is_empty() {
        Vec::new()
    } else {
        snapshot
            .formations
            .ids()
            .filter(|id| {
                let row = snapshot.formations[*id];
                row.node == meta.node && row.voyage.is_none()
            })
            .collect()
    };
    if !forces.is_empty() {
        let holder = occupier.copied().or(snapshot.owners[meta.node]);
        for country in facts.defs.scenario.countries.ids() {
            let count = forces
                .iter()
                .filter(|id| snapshot.formations[**id].country == country)
                .count();
            match count {
                0 => {}
                c if holder == Some(country) => tags.push(counted(c, "force")),
                c => {
                    let name = facts.country(country);
                    tags.push(format!("{} of {name}", counted(c, "force")));
                }
            }
        }
    }
    // Forces matter more, and a badge with everything would cover the nodes around it.
    if tags.is_empty() {
        for &(key, label) in &[
            ("arsenal", "Arsenal"),
            ("shipyard", "Shipyard"),
            ("port", "Port"),
        ] {
            if node_has_building(facts, meta.node, key) {
                tags.push(label.to_owned());
            }
        }
    }
    let fill = if !forces.is_empty() {
        FORCES
    } else if tags.is_empty() {
        EMPTY
    } else {
        WORKS
    };
    let note = if forces.is_empty() {
        "No fleets or armies here".to_owned()
    } else {
        let names = forces.iter().map(|id| {
            let country = facts.country(snapshot.formations[*id].country);
            format!("{} ({country})", facts.formation(*id))
        });
        names.collect::<Vec<_>>().join(", ")
    };
    let arms = super::spatial::index_for(facts.defs).arms_good;
    meta.visual(
        fill,
        occupier.map_or(meta.owner_color, |country| country_color(Some(*country))),
        (!tags.is_empty()).then(|| tags.join(" · ")),
        Subject::Node(meta.node),
        arms.map(|good| Measure::Stock(meta.node, good)),
        Some(note),
    )
}
