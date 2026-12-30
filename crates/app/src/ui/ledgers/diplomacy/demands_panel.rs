//! Demands on one power: before a play, while one waits, and as the terms of a peace.

use defs::{CountryId, Demand, Demands, Measure, WarId, WorldCommand};
use egui::RichText;

use super::{line, order, start};
use crate::facts::diplomacy::DraftDemands;
use crate::facts::numbers::rounded;
use crate::selection::Subject;
use crate::ui::view::View;

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>, player: CountryId, power: CountryId) {
    let facts = view.facts;
    match facts.conflict_with(power) {
        Some((war, side)) if facts.is_fought(war) => peace(ui, view, player, power, war, side),
        Some((war, side)) => dispute(ui, view, player, war, side),
        None => {
            ui.strong("Demands");
            builder(ui, view, player, power);
        }
    }
}

/// Demands that lead to war unless one side gives in.
fn builder(ui: &mut egui::Ui, view: &mut View<'_>, player: CountryId, power: CountryId) {
    let demands = choose(ui, view, player, power);
    answer(ui, view, power, None, demands, "Would give in");
    let command = WorldCommand::StartPlay {
        country: player,
        target: power,
        demands,
    };
    line(ui, |ui| {
        if let Some(obstacle) = view.facts.peace_kept_by(player, power) {
            ui.weak(obstacle);
        } else if demands == Demands::default() {
            ui.weak("Tick what to demand");
        } else {
            let hover = "It leads to war unless one side gives in. Allies join both sides.";
            order(ui, view, "Make demands", hover, command);
        }
    });
}

/// A line to tick for everything that can be demanded, with what it costs the other side.
fn choose(
    ui: &mut egui::Ui,
    view: &mut View<'_>,
    country: CountryId,
    target: CountryId,
) -> Demands {
    let possible = view.facts.demandable(target);
    view.shell.negotiation.keep(&possible);
    for demand in possible {
        let cost = Measure::DemandCost {
            country,
            target,
            demand,
        };
        line(ui, |ui| {
            view.number(ui, cost);
            ui.weak("costs it");
            start(ui, |ui| tick(ui, view, demand));
        });
    }
    view.shell.negotiation.demands()
}

fn tick(ui: &mut egui::Ui, view: &mut View<'_>, demand: Demand) {
    let negotiation = &mut view.shell.negotiation;
    let mut ticked = negotiation.is_demanded(demand);
    let free = ticked || !negotiation.is_full();
    let checkbox = egui::Checkbox::new(&mut ticked, view.facts.demand(demand));
    let response = ui.add_enabled(free, checkbox);
    let full = format!("No more than {} at once", Demands::MOST);
    if response.on_disabled_hover_text(full).changed() {
        negotiation.toggle(demand);
    }
}

/// What the other side makes of a draft, which opens the terms it adds up.
fn answer(
    ui: &mut egui::Ui,
    view: &mut View<'_>,
    target: CountryId,
    war: Option<WarId>,
    demands: Demands,
    name: &str,
) {
    let draft = DraftDemands {
        target,
        war,
        demands,
    };
    let Some(answer) = view.facts.answer_to(draft) else {
        return;
    };
    let Some(unit) = view.facts.answer_before(draft) else {
        return;
    };
    ui.separator();
    line(ui, |ui| {
        let text = RichText::new(rounded(unit, answer.value)).monospace();
        view.link_to(ui, text, Subject::DraftDemands(draft));
        ui.weak(if answer.value >= 0.0 { "yes" } else { "no" });
        start(ui, |ui| {
            ui.label(name).on_hover_text("From 0 points on");
        });
    });
}

/// Demands are made, and it is not war yet.
fn dispute(ui: &mut egui::Ui, view: &mut View<'_>, country: CountryId, war: WarId, side: usize) {
    let row = &view.facts.snapshot.wars[war];
    ui.strong(if side == 0 {
        "Our demands"
    } else {
        "Demands of us"
    });
    ui.label(view.facts.demands(&row.sides[0].demands()));
    line(ui, |ui| {
        view.number(ui, Measure::PlayDays(war));
        start(ui, |ui| view.name(ui, "Days until war", Subject::War(war)));
    });
    if !leads(ui, view, country, war, side) {
        return;
    }
    let (concede, hover) = if side == 0 {
        ("Drop demands", "It ends without a war, and we get nothing")
    } else {
        ("Give in", "It ends without a war, and they get all of it")
    };
    line(ui, |ui| {
        let declare = WorldCommand::DeclareWar { country, war };
        order(ui, view, "Declare war", "Do not wait any longer", declare);
        order(
            ui,
            view,
            concede,
            hover,
            WorldCommand::Concede { country, war },
        );
    });
}

/// Only the leader of a side decides anything for it.
fn leads(ui: &mut egui::Ui, view: &View<'_>, country: CountryId, war: WarId, side: usize) -> bool {
    let leader = view.facts.snapshot.wars[war].sides[side].members.first();
    let leads = leader == Some(&country);
    if let Some(leader) = leader.filter(|_| !leads) {
        ui.weak(format!(
            "{} decides for our side.",
            view.facts.country(*leader)
        ));
    }
    leads
}

fn peace(
    ui: &mut egui::Ui,
    view: &mut View<'_>,
    country: CountryId,
    power: CountryId,
    war: WarId,
    side: usize,
) {
    ui.strong("Peace terms");
    if !leads(ui, view, country, war, side) {
        return;
    }
    let row = &view.facts.snapshot.wars[war];
    if let Some(offer) = row.sides[1 - side].offer {
        ui.label(format!("They ask for: {}", view.facts.bargain(&offer)));
        line(ui, |ui| {
            let sign = WorldCommand::AcceptPeace { country, war };
            order(ui, view, "Sign peace", "The war ends on their terms", sign);
            view.number(ui, Measure::OfferAcceptance { war, side });
            start(ui, |ui| {
                ui.label("Worth to us");
            });
        });
        ui.separator();
    }
    let demands = choose(ui, view, country, power);
    answer(ui, view, power, Some(war), demands, "Would sign");
    if let Some(offer) = row.sides[side].offer {
        ui.weak(format!("Our offer stands: {}", view.facts.bargain(&offer)));
        ui.weak("They decide on the first of the month.");
    }
    line(ui, |ui| {
        let hover = "They sign from 0 points on. Without demands, everything returns to its owner.";
        let offer = WorldCommand::OfferPeace {
            country,
            war,
            demands,
        };
        order(ui, view, "Offer peace", hover, offer);
    });
    if side == 1 {
        surrender(ui, view, country, war);
    }
}

/// Kept away from the offer, because it ends the war at once and on the worst terms.
fn surrender(ui: &mut egui::Ui, view: &mut View<'_>, country: CountryId, war: WarId) {
    let wanted = view
        .facts
        .demands(&view.facts.snapshot.wars[war].sides[0].demands());
    ui.separator();
    ui.label(format!("They went to war for: {wanted}"));
    line(ui, |ui| {
        let hover = "The war ends the next day, and they get all of it";
        let concede = WorldCommand::Concede { country, war };
        order(ui, view, "Give in", hover, concede);
    });
}
