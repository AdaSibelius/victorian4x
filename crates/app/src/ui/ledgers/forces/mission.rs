//! What a fleet or army does where it is, with a menu of what else it could do.

use defs::{Arm, CountryId, FormationId, LinkId, Mission, WorldCommand};
use egui::ComboBox;

use crate::facts::Facts;
use crate::ui::view::View;

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>, id: &FormationId) {
    let facts = view.facts;
    let row = facts.snapshot.formations[*id];
    let ordered = facts.ordered(|command| match command {
        WorldCommand::SetMission {
            formation, mission, ..
        } if formation == id => Some(*mission),
        _ => None,
    });
    let wanted = ordered.unwrap_or(row.mission);
    let name = |mission: Option<Mission>| match mission {
        Some(mission) => facts.mission(mission, row.country),
        None => "None".to_owned(),
    };
    let mut text = name(wanted);
    if wanted != row.mission {
        text = format!("→ {text}");
    }
    let Some(country) = facts.player().filter(|c| *c == row.country) else {
        ui.label(text);
        return;
    };
    if row.voyage.is_some() {
        ui.weak(text).on_hover_text("Under way");
        return;
    }
    let choices = choices(facts, *id, country);
    if choices.is_empty() {
        ui.weak(text)
            .on_hover_text("An army needs a front where it stands.");
        return;
    }
    ComboBox::from_id_salt(("mission", *id))
        .selected_text(text)
        .truncate()
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            for mission in std::iter::once(None).chain(choices.into_iter().map(Some)) {
                let chosen = ui.selectable_label(mission == wanted, name(mission));
                if chosen.clicked() && mission != wanted {
                    view.order(WorldCommand::SetMission {
                        country,
                        formation: *id,
                        mission,
                    });
                }
            }
        });
}

/// Fronts that start where an army stands, or all sea lanes for a fleet. Whether its coal lasts
/// that far is for the simulation to say.
fn choices(facts: Facts<'_>, id: FormationId, country: CountryId) -> Vec<Mission> {
    let row = facts.snapshot.formations[id];
    if facts.design_arm(row.design) == Some(Arm::Ships) {
        let is_sea = |lane: &LinkId| {
            let mode = facts.defs.scenario.links[*lane].mode;
            facts.defs.link_modes[mode].sea
        };
        let lanes = facts.snapshot.links.ids().filter(is_sea);
        return lanes.map(Mission::SeaLane).collect();
    }
    let fronts = &facts.snapshot.fronts;
    let starts_here = |front: &defs::FrontId| {
        let found = &fronts[*front];
        let side = facts.snapshot.wars[found.war].side_of(country);
        found.open && side.is_some_and(|side| found.ends[side] == row.node)
    };
    let fronts = fronts.ids().filter(starts_here);
    fronts.map(Mission::Front).collect()
}
