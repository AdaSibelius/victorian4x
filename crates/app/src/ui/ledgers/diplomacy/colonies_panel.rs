//! Frontiers that nobody owns yet, and the colonies under way on them.

use defs::{CountryId, Measure, NodeId, WorldCommand};

use super::{line, order, start};
use crate::selection::Subject;
use crate::ui::view::View;

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>, player: CountryId) {
    ui.strong("Frontier Colonies");
    let owners = &view.facts.snapshot.owners;
    let frontiers: Vec<_> = owners
        .ids()
        .filter(|node| owners[*node].is_none())
        .collect();
    if frontiers.is_empty() {
        ui.weak("No frontier is left.");
    }
    for node in frontiers {
        frontier(ui, view, player, node);
    }
}

fn frontier(ui: &mut egui::Ui, view: &mut View<'_>, player: CountryId, node: NodeId) {
    let founder = view.facts.snapshot.colonies.get(&node).copied();
    let country = player;
    line(ui, |ui| {
        match founder {
            Some(founder) => {
                if founder == player {
                    let hover = "Its supplies are lost";
                    let command = WorldCommand::AbandonColony { country, node };
                    order(ui, view, "Abandon", hover, command);
                }
                ui.weak("a month");
                view.number(ui, Measure::ColonyGrowth(node));
                view.number(ui, Measure::ColonyProgress(node));
                ui.weak(view.facts.country(founder));
            }
            None => {
                let hover = "Set up an outpost. It takes supplies and bureaucracy every month, \
                             a colonial law that allows it, and a way there.";
                let command = WorldCommand::ClaimFrontier { country, node };
                order(ui, view, "Launch", hover, command);
                ui.weak("free");
            }
        }
        let name = view.facts.node(node);
        start(ui, |ui| view.name(ui, name, Subject::Node(node)));
    });
}
