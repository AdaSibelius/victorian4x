//! What is agreed and offered between the player and one power.

use defs::{CountryId, Measure, Pact, TreatyId, TreatyPhase, TreatyRow, TreatyTerms, WorldCommand};

use super::{line, order, start};
use crate::facts::diplomacy::pact_name;
use crate::selection::Subject;
use crate::ui::view::View;

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>, player: CountryId, power: CountryId) {
    ui.strong(format!("{}: Treaties", view.facts.country(power)));
    let treaties: Vec<_> = view.facts.treaties_between(player, power).collect();
    for pact in Pact::ALL {
        let found = treaties
            .iter()
            .find(|(_, row)| row.terms == TreatyTerms::Pact(pact));
        match found {
            Some((id, row)) => agreed(ui, view, player, *id, row),
            None => proposal(ui, view, player, power, pact),
        }
    }
    for (id, row) in &treaties {
        if !matches!(row.terms, TreatyTerms::Pact(_)) {
            agreed(ui, view, player, *id, row);
        }
    }
    let offered = |row: &TreatyRow| {
        matches!(row.phase, TreatyPhase::Proposed { .. }) && row.countries == [power, player]
    };
    let offers = treaties.iter().filter(|(_, row)| offered(row));
    for (index, (id, row)) in offers.enumerate() {
        if index == 0 {
            ui.add_space(6.0);
            ui.strong(format!("Offered by {}", view.facts.country(power)));
        }
        answer(ui, view, player, *id, row);
    }
}

/// A pact that could be signed, and what the other country would make of it.
fn proposal(
    ui: &mut egui::Ui,
    view: &mut View<'_>,
    country: CountryId,
    partner: CountryId,
    pact: Pact,
) {
    let command = WorldCommand::ProposePact {
        country,
        partner,
        pact,
    };
    let answer = Measure::PactAcceptance {
        country,
        partner,
        pact,
    };
    let is_enemy = view.facts.conflict_with(partner).is_some();
    line(ui, |ui| {
        if is_enemy {
            ui.weak("Not with an enemy");
        } else if view.facts.figure(answer).is_none() {
            ui.weak("Not possible").on_hover_text(match pact {
                Pact::Protection => {
                    "Only a great power protects others, and only one of them the same country"
                }
                Pact::Partition => "Both must have a frontier within reach",
                _ => "One of the two belongs to a customs union already",
            });
        } else {
            let hover = "It answers on the first of the month, and signs from 0 points on";
            order(ui, view, "Propose", hover, command);
        }
        view.number(ui, answer);
        start(ui, |ui| {
            ui.label(pact_name(pact));
        });
    });
}

/// Something in force, or our own proposal that waits for an answer.
fn agreed(
    ui: &mut egui::Ui,
    view: &mut View<'_>,
    player: CountryId,
    treaty: TreatyId,
    row: &TreatyRow,
) {
    let in_force = matches!(row.phase, TreatyPhase::InForce { .. });
    let ours = row.countries[0] == player;
    let is_pact = matches!(row.terms, TreatyTerms::Pact(_));
    let state = match (in_force, ours) {
        (true, _) => "in force",
        (false, true) => "offered",
        (false, false) => "their offer, below",
    };
    let command = WorldCommand::EndTreaty {
        country: player,
        treaty,
    };
    line(ui, |ui| {
        if in_force && row.terms != TreatyTerms::Truce && (is_pact || ours) {
            let hover = if is_pact {
                "Break the pact. Relations suffer for it."
            } else {
                "Give up what the war brought"
            };
            order(ui, view, "End", hover, command);
        } else if !in_force && ours {
            order(ui, view, "Take back", "Withdraw the proposal", command);
        }
        days(ui, view, treaty);
        ui.weak(state);
        let name = view.facts.terms(row.terms);
        start(ui, |ui| view.name(ui, name, Subject::Treaty(treaty)));
    });
}

fn days(ui: &mut egui::Ui, view: &mut View<'_>, treaty: TreatyId) {
    let left = Measure::TreatyDays(treaty);
    if view.facts.figure(left).is_some() {
        ui.weak("days left");
        view.number(ui, left);
    }
}

/// Their proposal, with what it is worth to us by the same rules that they judge ours by.
fn answer(
    ui: &mut egui::Ui,
    view: &mut View<'_>,
    country: CountryId,
    treaty: TreatyId,
    row: &TreatyRow,
) {
    let TreatyTerms::Pact(pact) = row.terms else {
        return;
    };
    let reply = |accept| WorldCommand::AnswerPact {
        country,
        treaty,
        accept,
    };
    line(ui, |ui| {
        order(ui, view, "Refuse", "Turn it down", reply(false));
        order(
            ui,
            view,
            "Sign",
            "It is in force from the next day",
            reply(true),
        );
        days(ui, view, treaty);
        let worth = Measure::PactAcceptance {
            country: row.countries[0],
            partner: country,
            pact,
        };
        view.number(ui, worth);
        ui.weak("worth to us");
        start(ui, |ui| {
            view.name(ui, pact_name(pact), Subject::Treaty(treaty))
        });
    });
}
