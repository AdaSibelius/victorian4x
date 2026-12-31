//! Demands on one power: before a play, while one waits, and as the terms of a peace.

use defs::{CountryId, Demand, Demands, Measure, WarId, WorldCommand};

use super::{line, order, start};
use crate::facts::drafts::{Draft, DraftDemands};
use crate::selection::Subject;
use crate::talks::DiplomacyPage;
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
    let draft = Draft::Demands(DraftDemands {
        target,
        war,
        demands,
    });
    ui.separator();
    super::answer(ui, view, draft, name);
}

/// Demands are made, and it is not war yet.
fn dispute(ui: &mut egui::Ui, view: &mut View<'_>, country: CountryId, war: WarId, side: usize) {
    let row = &view.facts.snapshot.wars[war];
    for (by, title) in [(1 - side, "Demands of us"), (side, "Our demands")] {
        let demands = row.sides[by].demands();
        if !demands.is_empty() {
            ui.strong(title);
            ui.label(view.facts.demands(&demands));
        }
    }
    line(ui, |ui| {
        view.number(ui, Measure::PlayDays(war));
        start(ui, |ui| view.name(ui, "Days until war", Subject::War(war)));
    });
    line(ui, |ui| {
        let hover = "Counter-demands, a conference, and who else takes sides";
        if ui.button("Negotiate").on_hover_text(hover).clicked() {
            view.shell.select(Subject::War(war));
            view.shell.diplomacy_page = DiplomacyPage::Concert;
        }
    });
    if leads(ui, view, country, war, side) {
        end_dispute(ui, view, country, war, side);
    }
}

/// Go to war at once, or give up on what the other side does not grant.
pub(super) fn end_dispute(
    ui: &mut egui::Ui,
    view: &mut View<'_>,
    country: CountryId,
    war: WarId,
    side: usize,
) {
    let asked = view.facts.snapshot.wars[war].sides[1 - side].demands();
    let (concede, hover) = if asked.is_empty() {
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
        ui.weak("They decide within a week.");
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
    let wanted = view.facts.snapshot.wars[war].sides[1 - side].demands();
    if !wanted.is_empty() {
        surrender(ui, view, country, war, side, &wanted);
    }
}

/// Kept away from the offer, because it ends the war at once and on the worst terms.
fn surrender(
    ui: &mut egui::Ui,
    view: &mut View<'_>,
    country: CountryId,
    war: WarId,
    side: usize,
    wanted: &Demands,
) {
    ui.separator();
    let title = match side {
        0 => "They demand",
        _ => "They went to war for",
    };
    ui.label(format!("{title}: {}", view.facts.demands(wanted)));
    line(ui, |ui| {
        let hover = "The war ends the next day, and they get all of it";
        let concede = WorldCommand::Concede { country, war };
        order(ui, view, "Give in", hover, concede);
    });
}
