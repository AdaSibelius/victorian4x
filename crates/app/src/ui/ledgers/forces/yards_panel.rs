//! Saved designs, OrderUnits controls, and Yard Queues table in F9.

use defs::{Arm, BuildingId, DesignId, DesignStat, Measure, WorldCommand, YardOrderRow};
use egui::{Button, ComboBox, DragValue};

use crate::facts::Order;
use crate::selection::Subject;
use crate::ui::ledgers::table::{self, Cell, Column};
use crate::ui::orders;
use crate::ui::view::View;

const YARD_ORDERS: [Column<YardOrderRow>; 6] = [
    Column::new(
        "Order",
        96.0,
        Cell::Name(|facts, row| {
            let label = format!("{}× {}", row.count, facts.design(row.design));
            Some((label, Subject::Project(row.id)))
        }),
    ),
    Column::new(
        "Yard",
        72.0,
        Cell::Name(|facts, row| {
            Some((
                facts.node(row.node).to_owned(),
                Subject::Building(row.building),
            ))
        }),
    ),
    Column::new(
        "State",
        68.0,
        Cell::Text(|facts, row| match facts.project_order(row.id) {
            Some(Order::Cancel) => "Cancelled".to_owned(),
            Some(Order::MoveTo(place)) => format!("→ #{}", place + 1),
            None if row.place == 0 => "Building".to_owned(),
            None => format!("Queued (#{})", row.place + 1),
        }),
    ),
    Column::new(
        "Goods",
        42.0,
        Cell::Number(|_, row| Some(Measure::Materials(row.id))),
    ),
    Column::new(
        "Work",
        42.0,
        Cell::Number(|_, row| Some(Measure::Progress(row.id))),
    ),
    Column::new(
        "",
        96.0,
        Cell::Control(|ui, view, row| orders::project(ui, view, row.id)),
    ),
];

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    saved_designs(ui, view);
    ui.separator();
    order_bar(ui, view);
    ui.separator();
    yard_queues(ui, view);
}

fn saved_designs(ui: &mut egui::Ui, view: &mut View<'_>) {
    ui.strong("Saved Designs");
    let Some(player) = view.facts.player() else {
        return;
    };
    let ours: Vec<DesignId> = view
        .facts
        .snapshot
        .designs
        .ids()
        .filter(|id| view.facts.snapshot.designs[*id].country == player)
        .collect();
    if ours.is_empty() {
        ui.weak("No saved designs yet. Assemble components on the left and click Save Design.");
        return;
    }
    for id in ours {
        let arm = view.facts.design_arm(id);
        ui.horizontal_wrapped(|ui| {
            let name = view.facts.design(id);
            view.name(ui, name, Subject::Design(id));
            match arm {
                Some(Arm::Ships) => {
                    ui.weak("Disp:");
                    view.number(ui, Measure::DesignStat(id, DesignStat::Displacement));
                    ui.weak("Kn:");
                    view.number(ui, Measure::DesignStat(id, DesignStat::Speed));
                    ui.weak("FP:");
                    view.number(ui, Measure::DesignStat(id, DesignStat::Firepower));
                }
                Some(Arm::Armies) => {
                    ui.weak("Men:");
                    view.number(ui, Measure::DesignStat(id, DesignStat::Soldiers));
                    ui.weak("FP:");
                    view.number(ui, Measure::DesignStat(id, DesignStat::Firepower));
                }
                None => {}
            }
            if ui.small_button("Edit").clicked() {
                let parts = view.facts.snapshot.designs[id].parts;
                view.shell.designer.load_from(view.facts.defs, parts);
            }
        });
    }
}

fn order_bar(ui: &mut egui::Ui, view: &mut View<'_>) {
    ui.strong("Queue Construction at Yard");
    let Some(player) = view.facts.player() else {
        return;
    };
    let designs: Vec<DesignId> = view
        .facts
        .snapshot
        .designs
        .ids()
        .filter(|id| view.facts.snapshot.designs[*id].country == player)
        .collect();
    if designs.is_empty() {
        ui.weak("Save a design first to queue ships or armies.");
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

    ui.horizontal_wrapped(|ui| {
        ComboBox::from_id_salt("f9_order_design")
            .selected_text(view.facts.design(chosen_design))
            .width(170.0)
            .show_ui(ui, |ui| {
                for id in &designs {
                    let label = view.facts.design(*id);
                    ui.selectable_value(&mut view.shell.designer.order_design, Some(*id), label);
                }
            });

        let yard_label = chosen_yard
            .map(|id| view.facts.building(id))
            .unwrap_or_else(|| "No matching yard".to_owned());
        ComboBox::from_id_salt("f9_order_yard")
            .selected_text(yard_label)
            .width(150.0)
            .show_ui(ui, |ui| {
                for id in &yards {
                    let label = view.facts.building(*id);
                    ui.selectable_value(&mut view.shell.designer.order_yard, Some(*id), label);
                }
            });

        ui.add(
            DragValue::new(&mut view.shell.designer.order_count)
                .range(1..=20)
                .prefix("×"),
        );

        let can_order = chosen_yard.is_some() && view.shell.designer.order_count > 0;
        if ui
            .add_enabled(can_order, Button::new("Order Units"))
            .clicked()
        {
            if let Some(building) = chosen_yard {
                view.order(WorldCommand::OrderUnits {
                    country: player,
                    building,
                    design: chosen_design,
                    count: view.shell.designer.order_count,
                });
            }
        }
    });
}

fn yard_queues(ui: &mut egui::Ui, view: &mut View<'_>) {
    ui.strong("Shipyard & Arsenal Queues");
    let rows: Vec<YardOrderRow> = view
        .facts
        .snapshot
        .yard_orders
        .iter()
        .copied()
        .filter(|row| view.facts.is_ours(row.node))
        .collect();
    if rows.is_empty() {
        crate::ui::empty_state(ui, "No ships or armies queued at your yards.");
        return;
    }
    let subject = |row: &YardOrderRow| Some(Subject::Project(row.id));
    table::show(ui, view, "yard_orders", &YARD_ORDERS, subject, rows);
}
