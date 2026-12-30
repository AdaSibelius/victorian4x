//! The Concert page of F10: crises and who takes sides in them, great powers, spheres, and
//! partitions.

mod actions;
mod blocs_panel;
mod crisis_panel;
mod partitions_panel;
mod powers_panel;

use defs::{CountryId, WarId, WarPhase};

use super::halves;
use crate::facts::Facts;
use crate::selection::Subject;
use crate::ui::view::View;

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>, player: CountryId) {
    let crisis = picked(view, player);
    if let Some(war) = crisis {
        view.shell.talks.about(war);
    }
    // A conference with its deal and the orders below it fits above in a window of 1280 by 800.
    crate::ui::ledgers::lower_part(ui, "concert_blocs", 0.22, |ui| {
        halves(ui, view, blocs_panel::show, partitions_panel::show);
    });
    halves(
        ui,
        view,
        |ui, view| crisis_panel::show(ui, view, player, crisis),
        |ui, view| powers_panel::show(ui, view, crisis),
    );
}

/// All that are not settled: those that can still be avoided first, and then the wars.
fn conflicts(facts: Facts<'_>) -> Vec<WarId> {
    let wars = &facts.snapshot.wars;
    let mut open: Vec<WarId> = wars
        .ids()
        .filter(|war| wars[*war].phase != WarPhase::Over)
        .collect();
    open.sort_by_key(|war| facts.is_fought(*war));
    open
}

/// The one that is selected, or else the player's own, or else the first.
fn picked(view: &View<'_>, player: CountryId) -> Option<WarId> {
    let open = conflicts(view.facts);
    let selected = match view.shell.selection.map(|selected| selected.subject) {
        Some(Subject::War(war)) => open.iter().find(|id| **id == war).copied(),
        _ => None,
    };
    let before = || view.shell.talks.war().filter(|war| open.contains(war));
    let ours = || view.facts.conflict_of(player).map(|(war, _)| war);
    let calls = || {
        let mut calls = open.iter().copied();
        calls.find(|war| view.facts.is_called(*war, player))
    };
    let own = || ours().or_else(calls);
    selected
        .or_else(before)
        .or_else(own)
        .or_else(|| open.first().copied())
}
