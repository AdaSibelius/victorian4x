//! Collapsible Event Log strip along the bottom, newest entry first.

mod entry;

use egui::RichText;
use egui_extras::{Column, TableBuilder};

use crate::shell::EventFilter;
use crate::ui::view::View;

use entry::{collect, filter, Entry};

pub fn show(ctx: &egui::Context, view: &mut View<'_>) {
    puffin::profile_function!();
    let open = view.shell.event_log_open;
    let changes = view.shell.problems.changes();
    let all_rows = collect(view.facts, &changes, view.shell.foreign_pacts);
    let total = all_rows.len();

    // Separate ids: the open strip remembers its dragged height, the closed one is one row.
    let panel = if open {
        egui::TopBottomPanel::bottom("event_log")
            .resizable(true)
            .default_height(130.0)
            .height_range(80.0..=360.0)
    } else {
        egui::TopBottomPanel::bottom("event_log_closed").resizable(false)
    };
    panel.show(ctx, |ui| {
        ui.horizontal(|ui| {
            let arrow = if open { "⏷" } else { "⏵" };
            let title = format!("{arrow} Event Log ({total})");
            if ui.add(egui::Button::new(title).frame(false)).clicked() {
                view.shell.event_log_open = !open;
            }
            if open {
                ui.separator();
                filter_controls(ui, view);
            }
        });
        if !open {
            return;
        }
        let filtered = filter(
            view.facts,
            all_rows,
            view.shell.event_filter,
            &view.shell.event_search,
        );
        if total == 0 {
            super::empty_state(ui, "No events yet.");
        } else if filtered.is_empty() {
            super::empty_state(ui, "No events match the active filter.");
        } else {
            entries(ui, view, &filtered);
        }
    });
}

/// Full filterable Event Log embedded inside the F11 Research & Event Log screen.
pub fn show_embedded(ui: &mut egui::Ui, view: &mut View<'_>) {
    let changes = view.shell.problems.changes();
    let all_rows = collect(view.facts, &changes, view.shell.foreign_pacts);
    let total = all_rows.len();
    ui.horizontal_wrapped(|ui| {
        ui.strong(format!("Event Log ({total})"));
        ui.separator();
        filter_controls(ui, view);
    });
    ui.add_space(2.0);
    let filtered = filter(
        view.facts,
        all_rows,
        view.shell.event_filter,
        &view.shell.event_search,
    );
    if total == 0 {
        super::empty_state(ui, "No events yet.");
    } else if filtered.is_empty() {
        super::empty_state(ui, "No events match the active filter.");
    } else {
        entries(ui, view, &filtered);
    }
}

fn filter_controls(ui: &mut egui::Ui, view: &mut View<'_>) {
    for kind in EventFilter::ALL {
        ui.selectable_value(&mut view.shell.event_filter, kind, kind.label());
    }
    ui.checkbox(&mut view.shell.foreign_pacts, "Foreign pacts")
        .on_hover_text("Also list pacts between other countries");
    ui.add_space(6.0);
    let edit = egui::TextEdit::singleline(&mut view.shell.event_search)
        .hint_text("Filter log…")
        .desired_width(150.0);
    ui.add(edit);
    if !view.shell.event_search.is_empty()
        && ui
            .small_button("Clear")
            .on_hover_text("Clear filter")
            .clicked()
    {
        view.shell.event_search.clear();
    }
}

fn entries(ui: &mut egui::Ui, view: &mut View<'_>, rows: &[Entry<'_>]) {
    let row_height = ui.text_style_height(&egui::TextStyle::Body) + 2.0;
    TableBuilder::new(ui)
        .striped(true)
        .auto_shrink(false)
        // The default minimum of 200 would push the strip open past its dragged height.
        .min_scrolled_height(0.0)
        .column(Column::exact(96.0))
        .column(Column::exact(72.0))
        .column(Column::remainder())
        .body(|body| {
            body.rows(row_height, rows.len(), |mut row| {
                let (item, facts) = (rows[row.index()], view.facts);
                row.col(|ui| {
                    ui.monospace(item.date(facts).to_string());
                });
                row.col(|ui| {
                    let color = match item.kind() {
                        EventFilter::Alerts => ui.visuals().warn_fg_color,
                        EventFilter::Orders => ui.visuals().hyperlink_color,
                        _ => ui.visuals().weak_text_color(),
                    };
                    ui.label(RichText::new(item.tag(facts)).color(color));
                });
                row.col(|ui| {
                    if item.leads_somewhere(facts) {
                        let link = ui
                            .add(
                                egui::Label::new(
                                    RichText::new(item.text(facts))
                                        .color(ui.visuals().hyperlink_color),
                                )
                                .selectable(false)
                                .truncate()
                                .sense(egui::Sense::click()),
                            )
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        if link.clicked() {
                            item.follow(facts, view.shell);
                        }
                    } else {
                        ui.label(item.text(facts));
                    }
                });
            });
        });
}
