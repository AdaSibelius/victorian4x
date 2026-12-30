//! Every other country at a glance: how it stands to the player and how dangerous it is.

use defs::{CountryId, Measure, TreatyPhase, TreatyTerms};

use crate::facts::Facts;
use crate::selection::Subject;
use crate::ui::ledgers::table::{self, Cell, Column};
use crate::ui::view::View;

const POWERS: [Column<CountryId>; 6] = [
    Column::new(
        "Country",
        100.0,
        Cell::Name(|facts, id| Some((facts.country(*id).to_owned(), Subject::Country(*id)))),
    ),
    Column::new(
        "Relations",
        80.0,
        Cell::Number(|facts, id| Some(Measure::Relations(*id, facts.player()?))),
    ),
    Column::new(
        "Power",
        65.0,
        Cell::Number(|_, id| Some(Measure::NationalPower(*id))),
    ),
    Column::new("Treaties", 240.0, Cell::Text(treaties)),
    Column::new("Status", 145.0, Cell::Text(status)),
    Column::new(
        "Threat",
        65.0,
        Cell::Number(|facts, id| {
            Some(Measure::Threat {
                country: *id,
                target: facts.player()?,
            })
        }),
    ),
];

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>, rivals: Vec<CountryId>) {
    // The header, a line for each, and room for a scroll bar below them.
    let line = ui.spacing().interact_size.y + 2.0 + ui.spacing().item_spacing.y;
    let all = line * (rivals.len() + 1) as f32 + 10.0;
    // The table scrolls on a map with many countries.
    let height = all.min(ui.available_height() * 0.35);
    egui::TopBottomPanel::top("diplomacy_powers")
        .exact_height(height)
        .frame(egui::Frame::new())
        .show_inside(ui, |ui| {
            let subject = |id: &CountryId| Some(Subject::Country(*id));
            table::show(ui, view, "powers", &POWERS, subject, rivals);
        });
}

fn treaties(facts: Facts<'_>, id: &CountryId) -> String {
    let Some(player) = facts.player() else {
        return String::new();
    };
    let in_force = facts.treaties_between(player, *id).filter(|(_, row)| {
        matches!(row.phase, TreatyPhase::InForce { .. }) && row.terms != TreatyTerms::Truce
    });
    let names: Vec<_> = in_force.map(|(_, row)| facts.terms(row.terms)).collect();
    if names.is_empty() {
        return "–".to_owned();
    }
    names.join(", ")
}

fn status(facts: Facts<'_>, id: &CountryId) -> String {
    let fought = |war| facts.is_fought(war);
    let bound_by_truce = || {
        let mut treaties = facts.player().into_iter();
        treaties.any(|player| {
            let mut ours = facts.treaties_between(player, *id);
            ours.any(|(_, row)| row.terms == TreatyTerms::Truce)
        })
    };
    match (facts.conflict_with(*id), facts.conflict_of(*id)) {
        (Some((war, _)), _) if fought(war) => "At war with us",
        (Some((_, 0)), _) => "Our demands stand",
        (Some(_), _) => "Makes demands of us",
        (None, Some((war, _))) if fought(war) => "At war",
        (None, Some(_)) => "In a dispute",
        (None, None) if bound_by_truce() => "Truce",
        (None, None) => "Peace",
    }
    .to_owned()
}
