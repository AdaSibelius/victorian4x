//! The great powers, how much weight each of them has, and where it stands in the picked crisis.

use defs::{CountryId, CrisisMeasure, Measure, WarId};

use super::super::{line, start};
use crate::facts::Facts;
use crate::selection::Subject;
use crate::ui::view::View;

pub(super) fn show(ui: &mut egui::Ui, view: &mut View<'_>, crisis: Option<WarId>) {
    let facts = view.facts;
    ui.strong("Great powers");
    for country in &facts.snapshot.great_powers {
        line(ui, |ui| {
            view.number(ui, Measure::Standing(*country));
            ui.weak("weight");
            let name = facts.country(*country);
            start(ui, |ui| view.name(ui, name, Subject::Country(*country)));
        });
        if let Some(war) = crisis {
            ui.indent(country, |ui| stance(ui, view, war, *country));
        }
    }
    for [first, second] in &facts.snapshot.naval_races {
        let names = [*first, *second].map(|country| facts.country(country));
        ui.weak(format!("Naval race: {} and {}", names[0], names[1]));
    }
}

/// The side that it is on, or what speaks for joining each of them.
fn stance(ui: &mut egui::Ui, view: &mut View<'_>, war: WarId, country: CountryId) {
    let facts = view.facts;
    let row = &facts.snapshot.wars[war];
    if let Some(side) = row.side_of(country) {
        let leader = row.sides[side].members[0];
        ui.label(match leader == country {
            true => "Leads a side".to_owned(),
            false => format!("With {}", facts.country(leader)),
        });
        return;
    }
    if let Some(why) = away(facts, war, country) {
        ui.weak(why);
        return;
    }
    for side in [0, 1] {
        line(ui, |ui| {
            let leader = facts.leader(war, side);
            let worth = CrisisMeasure::Backing {
                war,
                leader,
                country,
            };
            view.number(ui, Measure::Crisis(worth));
            let leader = facts.country(leader);
            start(ui, |ui| ui.weak(format!("Joining {leader}")));
        });
    }
}

/// Why it cannot take a side any more.
fn away(facts: Facts<'_>, war: WarId, country: CountryId) -> Option<&'static str> {
    if facts.conflict_of(country).is_some() {
        return Some("In a conflict of its own");
    }
    facts.snapshot.wars[war]
        .phase
        .war_on()
        .is_none()
        .then_some("Stays out of the war")
}
