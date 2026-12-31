//! Every conflict of the day, and one of them in full: who stands on each side, what they demand,
//! and what they offer.

use defs::{Claim, CountryId, CrisisMeasure, Measure, WarId, WarPhase};

use egui::{Label, RichText};

use super::super::{line, start};
use super::{actions, conflicts};
use crate::selection::Subject;
use crate::ui::view::View;

pub(super) fn show(
    ui: &mut egui::Ui,
    view: &mut View<'_>,
    player: CountryId,
    picked: Option<WarId>,
) {
    ui.strong("Crises");
    for war in conflicts(view.facts) {
        line(ui, |ui| {
            stage(ui, view, war);
            let name = view.facts.war(war);
            start(ui, |ui| view.name(ui, name, Subject::War(war)));
        });
    }
    let Some(war) = picked else {
        ui.weak("No country makes demands of another.");
        return;
    };
    for side in [0, 1] {
        ui.separator();
        party(ui, view, war, side);
    }
    ui.separator();
    actions::show(ui, view, player, war);
}

/// How far it is from a war, or that it came to one.
fn stage(ui: &mut egui::Ui, view: &mut View<'_>, war: WarId) {
    let row = &view.facts.snapshot.wars[war];
    if !row.asked.is_empty() {
        ui.weak("days to agree");
        view.number(ui, Measure::Crisis(CrisisMeasure::AnswerDays { war }));
        ui.weak("Deal signed,");
        return;
    }
    if row.phase.war_on().is_none() {
        ui.weak("War");
        return;
    }
    ui.weak("days");
    view.number(ui, Measure::PlayDays(war));
    ui.weak(match row.phase {
        WarPhase::Conference { .. } => "Conference, war in",
        _ => "War in",
    });
}

fn party(ui: &mut egui::Ui, view: &mut View<'_>, war: WarId, side: usize) {
    let facts = view.facts;
    let row = &facts.snapshot.wars[war];
    let ours = &row.sides[side];
    let fought = facts.is_fought(war);
    line(ui, |ui| {
        if fought {
            view.number(
                ui,
                Measure::Crisis(CrisisMeasure::Exhaustion {
                    war,
                    leader: ours.members[0],
                }),
            );
            ui.weak("exhausted");
            view.number(ui, Measure::WarScore { war, side });
            ui.weak("score");
        } else {
            view.number(
                ui,
                Measure::Crisis(CrisisMeasure::PowerOfSide {
                    war,
                    leader: ours.members[0],
                }),
            );
            ui.weak("power there");
        }
        let name = RichText::new(facts.members(row, side)).strong();
        start(ui, |ui| ui.add(Label::new(name).truncate()));
    });
    // The title names the others only by their number.
    if ours.members.len() > 2 {
        ui.horizontal_wrapped(|ui| {
            for country in &ours.members {
                view.name(ui, facts.country(*country), Subject::Country(*country));
            }
        });
    }
    if !ours.called.is_empty() {
        let called: Vec<_> = ours.called.iter().map(|id| facts.country(*id)).collect();
        ui.weak(format!("Called for help: {}", called.join(", ")));
    }
    if ours.claims.is_empty() {
        ui.weak("Demands nothing");
    }
    for Claim { by, demand } in &ours.claims {
        line(ui, |ui| {
            if !fought {
                let demand = *demand;
                view.number(
                    ui,
                    Measure::Stake {
                        war,
                        leader: ours.members[0],
                        demand,
                    },
                );
                ui.weak("worth");
            }
            let text = format!("{}, for {}", facts.demand(*demand), facts.country(*by));
            start(ui, |ui| ui.label(text));
        });
    }
    if let Some(offer) = ours.offer {
        ui.label(format!("Offers: {}", facts.bargain(&offer)));
        line(ui, |ui| {
            let side = 1 - side;
            let worth = match fought {
                true => Measure::OfferAcceptance { war, side },
                false => Measure::Crisis(CrisisMeasure::Offer {
                    war,
                    leader: facts.leader(war, side),
                }),
            };
            view.number(ui, worth);
            start(ui, |ui| ui.weak("Worth to the other side"));
        });
    }
}
