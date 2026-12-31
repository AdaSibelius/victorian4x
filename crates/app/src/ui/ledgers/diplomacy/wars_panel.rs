//! Every play and war of the day, its fronts, and the sea lanes it closes.

use defs::{CountryId, FrontId, LinkId, Measure, WarId, WarPhase};

use super::{line, start};
use crate::selection::Subject;
use crate::ui::view::View;

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>, player: CountryId) {
    ui.strong("Wars and fronts");
    let wars = &view.facts.snapshot.wars;
    let going_on: Vec<_> = wars
        .ids()
        .filter(|war| wars[*war].phase != WarPhase::Over)
        .collect();
    if going_on.is_empty() {
        ui.weak("Nobody is at war.");
    }
    for war in going_on {
        // As our side sees it, or as those who made the demands do.
        let side = wars[war].side_of(player).unwrap_or(0);
        conflict(ui, view, war, side);
    }
    for lane in view.facts.snapshot.links.ids() {
        blockade(ui, view, lane);
    }
}

fn conflict(ui: &mut egui::Ui, view: &mut View<'_>, war: WarId, side: usize) {
    let facts = view.facts;
    line(ui, |ui| {
        if facts.is_fought(war) {
            view.number(ui, Measure::WarScore { war, side });
            let members = facts.members(&facts.snapshot.wars[war], side);
            ui.weak(format!("score of {members}"));
        } else {
            ui.weak("days");
            view.number(ui, Measure::PlayDays(war));
            ui.weak("war in");
        }
        start(ui, |ui| view.name(ui, facts.war(war), Subject::War(war)));
    });
    let fronts = &facts.snapshot.fronts;
    for front in fronts.ids() {
        if fronts[front].war == war && fronts[front].open {
            line_of_battle(ui, view, front, side);
        }
    }
}

/// Where a front stands, and the power on both sides of whoever attacks there.
fn line_of_battle(ui: &mut egui::Ui, view: &mut View<'_>, front: FrontId, ours: usize) {
    let facts = view.facts;
    let position = Measure::FrontPosition(front);
    let attack = |side| Measure::FrontAttack { front, side };
    let is_attacked = facts.value(attack(1 - ours)).unwrap_or(0.0) > 0.0
        && facts.value(attack(ours)).unwrap_or(0.0) <= 0.0;
    let attacker = if is_attacked { 1 - ours } else { ours };
    ui.indent(front, |ui| {
        line(ui, |ui| {
            view.number(ui, position);
            let name = facts.front(front);
            start(ui, |ui| view.name(ui, name, Subject::Front(front)));
        });
        line(ui, |ui| {
            let defense = Measure::FrontDefense {
                front,
                side: 1 - attacker,
            };
            view.number(ui, defense);
            ui.weak("Def");
            view.number(ui, attack(attacker));
            ui.weak("Att");
        });
    });
}

fn blockade(ui: &mut egui::Ui, view: &mut View<'_>, lane: LinkId) {
    let measure = Measure::Blockade(lane);
    if view.facts.value(measure).is_some_and(|share| share > 0.0) {
        line(ui, |ui| {
            view.number(ui, measure);
            ui.weak("closed");
            let name = format!("Blockade {}", view.facts.link(lane));
            start(ui, |ui| view.name(ui, name, Subject::Link(lane)));
        });
    }
}
