//! Our designs with their main numbers, to order again or to improve.

use defs::{Arm, DesignId, DesignStat, Measure};

use crate::facts::Facts;
use crate::selection::Subject;
use crate::ui::ledgers::panels::{line, start};
use crate::ui::view::View;

const SHIPS: &[(&str, DesignStat)] = &[
    ("Tons", DesignStat::Displacement),
    ("Kn", DesignStat::Speed),
    ("Fire", DesignStat::Firepower),
];
const ARMIES: &[(&str, DesignStat)] = &[
    ("Men", DesignStat::Soldiers),
    ("Fire", DesignStat::Firepower),
];
/// Room for one of these with its name.
const STAT: f32 = 63.0;

pub fn ours(facts: Facts<'_>) -> Vec<DesignId> {
    let designs = &facts.snapshot.designs;
    let ids = designs.ids();
    ids.filter(|id| Some(designs[*id].country) == facts.player())
        .collect()
}

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    ui.strong("Saved designs");
    let ours = ours(view.facts);
    if ours.is_empty() {
        ui.weak("Choose components on the left, and save them as a design.");
    }
    for id in ours {
        line(ui, |ui| {
            if ui.small_button("Edit").clicked() {
                let parts = view.facts.snapshot.designs[id].parts;
                view.shell.designer.load_from(view.facts.defs, parts);
            }
            start(ui, |ui| design(ui, view, id));
        });
    }
}

fn design(ui: &mut egui::Ui, view: &mut View<'_>, id: DesignId) {
    let stats = match view.facts.design_arm(id) {
        Some(Arm::Ships) => SHIPS,
        Some(Arm::Armies) => ARMIES,
        None => &[],
    };
    ui.scope(|ui| {
        ui.set_max_width(ui.available_width() - STAT * stats.len() as f32);
        view.name(ui, view.facts.design(id), Subject::Design(id));
    });
    for (name, stat) in stats {
        ui.weak(*name);
        view.short_number(ui, Measure::DesignStat(id, *stat));
    }
}
