//! Collapsible Event Log strip along the bottom, newest entry first.

use defs::Date;
use egui::RichText;
use egui_extras::{Column, TableBuilder};

use crate::alerts;
use crate::facts::numbers::rounded;
use crate::facts::Facts;
use crate::selection::Selection;
use crate::shell::{EventFilter, Screen};
use crate::ui::view::View;

#[derive(Clone, Debug)]
struct Row {
    date: Date,
    kind: EventFilter,
    tag: &'static str,
    text: String,
    /// Where a click on it leads.
    target: Option<(Screen, Selection)>,
}

pub fn show(ctx: &egui::Context, view: &mut View<'_>) {
    puffin::profile_function!();
    let open = view.shell.event_log_open;
    let all_rows = collect_rows(view.facts);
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
        let filtered = filter_rows(all_rows, view.shell.event_filter, &view.shell.event_search);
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
    let all_rows = collect_rows(view.facts);
    let total = all_rows.len();
    ui.horizontal_wrapped(|ui| {
        ui.strong(format!("Event Log ({total})"));
        ui.separator();
        filter_controls(ui, view);
    });
    ui.add_space(2.0);
    let filtered = filter_rows(all_rows, view.shell.event_filter, &view.shell.event_search);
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

fn collect_rows(facts: Facts<'_>) -> Vec<Row> {
    let snapshot = facts.snapshot;
    let mut rows = Vec::new();
    if let Some(refusal) = &snapshot.refusal {
        rows.push(Row {
            date: snapshot.date,
            kind: EventFilter::Orders,
            tag: "Order",
            text: format!("Order refused: {refusal}"),
            target: None,
        });
    }
    if !snapshot.waiting.is_empty() {
        rows.push(Row {
            date: snapshot.date,
            kind: EventFilter::Orders,
            tag: "Order",
            text: format!("{} order(s) queued for tomorrow.", snapshot.waiting.len()),
            target: None,
        });
    }
    for entry in snapshot.log.iter().rev() {
        let subject = facts.event_subject(entry.interrupt);
        rows.push(Row {
            date: entry.date,
            kind: EventFilter::Interrupts,
            tag: if subject.is_some() {
                "Diplomacy"
            } else {
                "Interrupt"
            },
            text: facts.event(entry.interrupt),
            target: subject.map(|subject| (Screen::Diplomacy, subject.into())),
        });
    }
    for alert in alerts::alerts(facts) {
        let subject = crate::selection::Subject::of(alert.measure);
        let value = facts
            .value(alert.measure)
            .map(|v| rounded(alert.measure, v))
            .unwrap_or_default();
        rows.push(Row {
            date: snapshot.date,
            kind: EventFilter::Alerts,
            tag: "Alert",
            text: format!("{} — {} ({value})", alert.kind, facts.subject(subject)),
            target: Some((alert.screen, alert.measure.into())),
        });
    }
    rows
}

fn filter_rows(rows: Vec<Row>, kind: EventFilter, search: &str) -> Vec<Row> {
    let needle = search.trim().to_lowercase();
    rows.into_iter()
        .filter(|row| {
            let kind_ok = kind == EventFilter::All || row.kind == kind;
            let text_ok = needle.is_empty()
                || row.text.to_lowercase().contains(&needle)
                || row.tag.to_lowercase().contains(&needle)
                || row.date.to_string().to_lowercase().contains(&needle);
            kind_ok && text_ok
        })
        .collect()
}

fn entries(ui: &mut egui::Ui, view: &mut View<'_>, rows: &[Row]) {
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
                let item = &rows[row.index()];
                row.col(|ui| {
                    ui.monospace(item.date.to_string());
                });
                row.col(|ui| {
                    let color = match item.kind {
                        EventFilter::Alerts => ui.visuals().warn_fg_color,
                        EventFilter::Orders => ui.visuals().hyperlink_color,
                        _ => ui.visuals().weak_text_color(),
                    };
                    ui.label(RichText::new(item.tag).color(color));
                });
                row.col(|ui| {
                    if let Some((screen, target)) = item.target {
                        let link = ui
                            .add(
                                egui::Label::new(
                                    RichText::new(&item.text).color(ui.visuals().hyperlink_color),
                                )
                                .selectable(false)
                                .truncate()
                                .sense(egui::Sense::click()),
                            )
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        if link.clicked() {
                            view.shell.docked = Some(screen);
                            view.shell.select(target);
                        }
                    } else {
                        ui.label(&item.text);
                    }
                });
            });
        });
}
