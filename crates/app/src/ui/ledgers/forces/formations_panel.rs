//! Fleets & Armies table in F9: readiness, live supply bars, range, status, missions, and moves.

use defs::{Arm, FormationId, GoodId, Measure, NodeId, WorldCommand};
use egui::{Color32, ComboBox, ProgressBar, RichText};

use crate::facts::Facts;
use crate::selection::Subject;
use crate::ui::ledgers::table::{self, Cell, Column};
use crate::ui::view::View;

const FORMATIONS: [Column<FormationId>; 11] = [
    Column::new(
        "Force",
        90.0,
        Cell::Name(|facts, id| Some((facts.formation(*id), Subject::Formation(*id)))),
    ),
    Column::new(
        "Design",
        150.0,
        Cell::Name(|facts, id| {
            let row = facts.snapshot.formations[*id];
            let label = format!("{}× {}", row.count, facts.design(row.design));
            Some((label, Subject::Design(row.design)))
        }),
    ),
    Column::new(
        "Location",
        90.0,
        Cell::Name(|facts, id| {
            let node = facts.snapshot.formations[*id].node;
            Some((facts.node(node).to_owned(), Subject::Node(node)))
        }),
    ),
    Column::new("Status", 150.0, Cell::Text(status_text)),
    // What can be ordered stays in sight in a dock of the usual width.
    Column::new("Mission", 175.0, Cell::Control(super::mission::show)),
    Column::new("Move", 125.0, Cell::Control(move_control)),
    Column::new(
        "Power",
        60.0,
        Cell::Number(|_, id| Some(Measure::Power(*id))),
    ),
    Column::new(
        "Strength",
        65.0,
        Cell::Number(|_, id| Some(Measure::Strength(*id))),
    ),
    Column::new("Readiness", 105.0, Cell::Control(readiness_cell)),
    Column::new("Stores", 185.0, Cell::Control(stores_cell)),
    Column::new(
        "Range (km)",
        75.0,
        Cell::Number(|facts, id| {
            let row = facts.snapshot.formations[*id];
            (facts.design_arm(row.design) == Some(Arm::Ships)).then_some(Measure::Range(*id))
        }),
    ),
];

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    let Some(player) = view.facts.player() else {
        return;
    };
    let rows: Vec<FormationId> = view
        .facts
        .snapshot
        .formations
        .ids()
        .filter(|id| view.facts.snapshot.formations[*id].country == player)
        .collect();
    if rows.is_empty() {
        crate::ui::empty_state(
            ui,
            "No active fleets or armies yet. Save a design and queue it at a yard.",
        );
        return;
    }
    let subject = |id: &FormationId| Some(Subject::Formation(*id));
    table::show(ui, view, "formations", &FORMATIONS, subject, rows);
}

fn status_text(facts: Facts<'_>, id: &FormationId) -> String {
    let row = facts.snapshot.formations[*id];
    if let Some(voyage) = row.voyage {
        let days = voyage.arrives.saturating_sub(facts.snapshot.days_elapsed);
        return format!("Under way → {} ({days}d)", facts.node(voyage.to));
    }
    if let Some(dest) = facts.pending_move(*id) {
        return format!("→ Ordered to {}", facts.node(dest));
    }
    match facts.design_arm(row.design) {
        Some(_) if row.mission.is_some() => "On a mission".to_owned(),
        Some(Arm::Ships) => "At anchor".to_owned(),
        _ => "In garrison".to_owned(),
    }
}

fn readiness_cell(ui: &mut egui::Ui, view: &mut View<'_>, id: &FormationId) {
    let measure = Measure::Readiness(*id);
    let val = view.facts.value(measure).unwrap_or(0.0);
    ui.horizontal(|ui| {
        let fill = bar_color(val);
        ui.add(
            ProgressBar::new(val.clamp(0.0, 1.0) as f32)
                .desired_width(42.0)
                .fill(fill),
        );
        view.number(ui, measure);
    });
}

fn stores_cell(ui: &mut egui::Ui, view: &mut View<'_>, id: &FormationId) {
    let goods: Vec<GoodId> = view
        .facts
        .defs
        .goods
        .ids()
        .filter(|good| view.facts.figure(Measure::Stores(*id, *good)).is_some())
        .collect();
    ui.horizontal(|ui| {
        for good in goods {
            let measure = Measure::Stores(*id, good);
            let val = view.facts.value(measure).unwrap_or(0.0);
            let short = short_good(&view.facts.defs.goods[good].key);
            let text = RichText::new(format!("{short}:{:.0}%", val * 100.0))
                .monospace()
                .small()
                .color(bar_color(val));
            view.link_to(ui, text, measure);
            ui.add_space(2.0);
        }
    });
}

fn short_good(key: &str) -> &str {
    match key {
        "coal" => "Coal",
        "arms_munitions" => "Arms",
        "grain" => "Grain",
        other => other,
    }
}

fn bar_color(share: f64) -> Color32 {
    if share >= 0.75 {
        Color32::from_rgb(90, 178, 120)
    } else if share >= 0.35 {
        Color32::from_rgb(218, 172, 74)
    } else {
        Color32::from_rgb(206, 94, 88)
    }
}

fn move_control(ui: &mut egui::Ui, view: &mut View<'_>, id: &FormationId) {
    let facts = view.facts;
    let row = facts.snapshot.formations[*id];
    let Some(country) = facts.player().filter(|c| *c == row.country) else {
        return;
    };
    if row.voyage.is_some() {
        ui.weak("Under way");
        return;
    }
    if let Some(dest) = facts.pending_move(*id) {
        ui.weak(format!("→ {}", facts.node(dest)))
            .on_hover_text("Move already ordered for tomorrow; wait until arrival to redirect.");
        return;
    }
    let is_ship = facts.design_arm(row.design) == Some(Arm::Ships);
    let destinations: Vec<NodeId> = facts
        .our_nodes()
        .filter(|node| *node != row.node && (!is_ship || facts.has_port(*node)))
        .collect();
    if destinations.is_empty() {
        ui.weak("–");
        return;
    }
    ComboBox::from_id_salt(("move_formation", *id))
        .selected_text("Move to…")
        .width(115.0)
        .show_ui(ui, |ui| {
            for dest in destinations {
                if ui.selectable_label(false, facts.node(dest)).clicked() {
                    view.order(WorldCommand::MoveFormation {
                        country,
                        formation: *id,
                        node: dest,
                    });
                }
            }
        });
}
