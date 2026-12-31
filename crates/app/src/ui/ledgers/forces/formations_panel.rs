//! Our fleets and armies: where they are and go, what they do, and how fit they are.

use defs::{Arm, FormationId, Measure, NodeId, WorldCommand};
use egui::{ComboBox, Label, RichText};

use crate::facts::numbers::{amount, short};
use crate::selection::Subject;
use crate::ui::ledgers::table::{self, Cell, Column};
use crate::ui::view::View;

const FORMATIONS: [Column<FormationId>; 10] = [
    Column::new(
        "Force",
        58.0,
        Cell::Name(|facts, id| Some((facts.formation(*id), Subject::Formation(*id)))),
    ),
    Column::new(
        "Design",
        128.0,
        Cell::Name(|facts, id| {
            let row = facts.snapshot.formations[*id];
            let label = format!("{}× {}", row.count, facts.design(row.design));
            Some((label, Subject::Design(row.design)))
        }),
    ),
    Column::new(
        "Place",
        92.0,
        Cell::Name(|facts, id| {
            let node = facts.snapshot.formations[*id].node;
            Some((facts.node(node).to_owned(), Subject::Node(node)))
        }),
    ),
    Column::new("Mission", 104.0, Cell::Control(super::mission::show)),
    Column::new("Move", 101.0, Cell::Control(move_control)),
    Column::new(
        "Power",
        44.0,
        Cell::Number(|_, id| Some(Measure::Power(*id))),
    ),
    Column::new(
        "Strength",
        54.0,
        Cell::Number(|_, id| Some(Measure::Strength(*id))),
    ),
    Column::new(
        "Readiness",
        60.0,
        Cell::Number(|_, id| Some(Measure::Readiness(*id))),
    ),
    Column::new("Lowest store", 78.0, Cell::Control(lowest_store)),
    Column::new(
        "Range",
        58.0,
        Cell::Number(|facts, id| {
            let row = facts.snapshot.formations[*id];
            (facts.design_arm(row.design) == Some(Arm::Ships)).then_some(Measure::Range(*id))
        }),
    ),
];

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    let Some(player) = view.facts.player() else {
        crate::ui::nobody_governs(ui);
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
            "There are no fleets or armies. Save a design, and order it at a yard.",
        );
        return;
    }
    let subject = |id: &FormationId| Some(Subject::Formation(*id));
    table::show(ui, view, "formations", &FORMATIONS, subject, rows);
}

/// Of all that a force carries, what it has the least of. The Inspector lists the rest.
fn lowest_store(ui: &mut egui::Ui, view: &mut View<'_>, id: &FormationId) {
    let facts = view.facts;
    let shares = facts.defs.goods.ids().filter_map(|good| {
        let measure = Measure::Stores(*id, good);
        Some((good, measure, facts.value(measure)?))
    });
    let Some((good, measure, share)) = shares.min_by(|a, b| a.2.total_cmp(&b.2)) else {
        return;
    };
    let name = short_good(&facts.defs.goods[good].key);
    let text = RichText::new(format!("{name} {}", short(measure, share)));
    // Used up before the week is over, and then the force gets less ready.
    if share * facts.defs.military.supply.stores_weeks < 1.0 {
        ui.visuals_mut().hyperlink_color = ui.visuals().warn_fg_color;
    }
    view.link_to(ui, text, measure);
}

fn short_good(key: &str) -> &str {
    match key {
        "coal" => "Coal",
        "arms_munitions" => "Arms",
        "grain" => "Grain",
        other => other,
    }
}

fn move_control(ui: &mut egui::Ui, view: &mut View<'_>, id: &FormationId) {
    let facts = view.facts;
    let row = facts.snapshot.formations[*id];
    let Some(country) = facts.player().filter(|c| *c == row.country) else {
        return;
    };
    if let Some(voyage) = row.voyage {
        let days = voyage.arrives.saturating_sub(facts.snapshot.days_elapsed);
        let days = amount(days as usize, ["day", "days"]);
        let text = format!("→ {}, {days}", facts.node(voyage.to));
        ui.add(Label::new(RichText::new(text).weak()).truncate());
        return;
    }
    if let Some(dest) = facts.pending_move(*id) {
        let text = RichText::new(format!("→ {}", facts.node(dest))).weak();
        ui.add(Label::new(text).truncate())
            .on_hover_text("Ordered. It can be sent elsewhere once it is there.");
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
        .width(ui.available_width())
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
