//! What the yards are to build, and what they build now.

use defs::{Arm, BuildingId, Measure, WorldCommand, YardOrderRow};
use egui::{Button, ComboBox, DragValue};

use super::saved_designs::ours;
use crate::facts::Order;
use crate::selection::Subject;
use crate::ui::ledgers::panels::line;
use crate::ui::ledgers::table::{self, widths, Cell, Column};
use crate::ui::orders;
use crate::ui::view::View;

/// In the smallest window only the names give way, so that an order can be cancelled there, too.
const YARD_ORDERS: [Column<YardOrderRow>; 5] = columns([84.0, 90.0]);
const NARROW: [Column<YardOrderRow>; 5] = columns([60.0, 66.0]);

const fn columns([order, place]: [f32; 2]) -> [Column<YardOrderRow>; 5] {
    [
        Column::new(
            "Order",
            order,
            Cell::Name(|facts, row| {
                let units = format!("{}× {}", row.count, facts.design(row.design));
                let label = match facts.project_order(row.id) {
                    Some(Order::MoveTo(place)) => format!("→ #{}, {units}", place + 1),
                    _ => units,
                };
                Some((label, Subject::Project(row.id)))
            }),
        ),
        Column::new(
            "Place",
            place,
            Cell::Name(|facts, row| {
                let place = facts.node(row.node).to_owned();
                Some((place, Subject::Building(row.building)))
            }),
        ),
        Column::new(
            "Goods",
            widths::FILLED,
            Cell::Number(|_, row| Some(Measure::Materials(row.id))),
        ),
        Column::new(
            "Work",
            widths::FILLED,
            Cell::Number(|_, row| Some(Measure::Progress(row.id))),
        ),
        Column::new("", 104.0, Cell::Control(controls)),
    ]
}

fn controls(ui: &mut egui::Ui, view: &mut View<'_>, row: &YardOrderRow) {
    if matches!(view.facts.project_order(row.id), Some(Order::Cancel)) {
        ui.weak("Cancelled");
    } else {
        orders::project(ui, view, row.id);
    }
}

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    order_bar(ui, view);
    ui.separator();
    yard_queues(ui, view);
}

fn order_bar(ui: &mut egui::Ui, view: &mut View<'_>) {
    ui.strong("Order at a yard");
    let Some(player) = view.facts.player() else {
        return;
    };
    let designs = ours(view.facts);
    if designs.is_empty() {
        ui.weak("Save a design first to order ships or armies.");
        return;
    }
    let chosen_design = view
        .shell
        .designer
        .order_design
        .filter(|id| designs.contains(id))
        .unwrap_or(designs[0]);
    view.shell.designer.order_design = Some(chosen_design);

    let arm = view.facts.design_arm(chosen_design).unwrap_or(Arm::Ships);
    let yards: Vec<BuildingId> = view
        .facts
        .snapshot
        .buildings
        .ids()
        .filter(|id| {
            let row = view.facts.snapshot.buildings[*id];
            view.facts.is_ours(row.node) && view.facts.is_yard(*id, arm)
        })
        .collect();
    let chosen_yard = view
        .shell
        .designer
        .order_yard
        .filter(|id| yards.contains(id))
        .or_else(|| yards.first().copied());
    view.shell.designer.order_yard = chosen_yard;

    let yard_label = chosen_yard.map_or_else(
        || "No matching yard".to_owned(),
        |id| view.facts.building(id),
    );
    let count = view.shell.designer.order_count;
    line(ui, |ui| {
        let can_order = chosen_yard.is_some() && count > 0;
        let button = ui.add_enabled(can_order, Button::new("Order"));
        if let Some(building) = chosen_yard.filter(|_| button.clicked()) {
            view.order(WorldCommand::OrderUnits {
                country: player,
                building,
                design: chosen_design,
                count,
            });
        }
        let designer = &mut view.shell.designer;
        let count = DragValue::new(&mut designer.order_count);
        ui.add(count.range(1..=20).prefix("×"));

        let facts = view.facts;
        let space = ui.available_width() - ui.spacing().item_spacing.x;
        let height = ui.spacing().interact_size.y;
        let mut menu = |id: &str, share: f32, text: String, add: &mut dyn FnMut(&mut egui::Ui)| {
            ui.allocate_ui(egui::vec2(share * space, height), |ui| {
                let menu = ComboBox::from_id_salt(id).selected_text(text);
                let menu = menu.width(ui.available_width()).truncate();
                menu.show_ui(ui, add);
            });
        };
        menu("f9_order_yard", 0.45, yard_label, &mut |ui| {
            for id in &yards {
                ui.selectable_value(&mut designer.order_yard, Some(*id), facts.building(*id));
            }
        });
        let design = facts.design(chosen_design);
        menu("f9_order_design", 0.55, design, &mut |ui| {
            for id in &designs {
                ui.selectable_value(&mut designer.order_design, Some(*id), facts.design(*id));
            }
        });
    });
}

fn yard_queues(ui: &mut egui::Ui, view: &mut View<'_>) {
    ui.strong("Yard queues");
    let rows: Vec<YardOrderRow> = view
        .facts
        .snapshot
        .yard_orders
        .iter()
        .copied()
        .filter(|row| view.facts.is_ours(row.node))
        .collect();
    if rows.is_empty() {
        ui.weak("No ships or armies are on order.");
        return;
    }
    let subject = |row: &YardOrderRow| Some(Subject::Project(row.id));
    let is_narrow = ui.available_width() < 400.0;
    let (id, columns) = if is_narrow {
        ("yard_orders_narrow", &NARROW)
    } else {
        ("yard_orders", &YARD_ORDERS)
    };
    table::show(ui, view, id, columns, subject, rows);
}
