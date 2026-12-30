//! Partitions of free frontiers, and what each side was left.

use defs::{CountryId, NodeId, Pact, TreatyId, TreatyPhase, TreatyTerms};

use crate::selection::Subject;
use crate::ui::view::View;

/// The Earth map has hundreds.
const NAMED: usize = 12;

pub(super) fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    ui.strong("Partitions");
    let facts = view.facts;
    let treaties = &facts.snapshot.treaties;
    let in_force = |id: &TreatyId| {
        treaties[*id].terms == TreatyTerms::Pact(Pact::Partition)
            && matches!(treaties[*id].phase, TreatyPhase::InForce { .. })
    };
    let partitions: Vec<TreatyId> = treaties.ids().filter(in_force).collect();
    if partitions.is_empty() {
        ui.weak("Every frontier is free for all.");
    }
    for id in partitions {
        view.name(ui, facts.treaty(id), Subject::Treaty(id));
        for country in treaties[id].countries {
            ui.indent((id, country), |ui| share(ui, view, id, country));
        }
    }
}

/// The frontiers that a treaty leaves to one of the two.
fn share(ui: &mut egui::Ui, view: &mut View<'_>, treaty: TreatyId, country: CountryId) {
    let facts = view.facts;
    let left = facts.snapshot.partitions.iter();
    let left = left.filter(|((id, _), to)| *id == treaty && **to == country);
    let nodes: Vec<NodeId> = left.map(|((_, node), _)| *node).collect();
    ui.horizontal_wrapped(|ui| {
        ui.weak(format!("For {}:", facts.country(country)));
        for node in nodes.iter().take(NAMED) {
            view.name(ui, facts.node(*node), Subject::Node(*node));
        }
        if nodes.is_empty() {
            ui.weak("nothing");
        } else if nodes.len() > NAMED {
            ui.weak(format!("and {} more", nodes.len() - NAMED));
        }
    });
}
