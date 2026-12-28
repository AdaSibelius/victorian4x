//! Collapsible Event Log strip along the bottom, newest entry first.

use defs::{Interrupt, LogEntry, Snapshot};
use egui_extras::{Column, TableBuilder};

use crate::shell::ShellState;

pub fn show(ctx: &egui::Context, shell: &mut ShellState, snapshot: &Snapshot) {
    puffin::profile_function!();
    let open = shell.event_log_open;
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
        let arrow = if open { "⏷" } else { "⏵" };
        let title = format!("{arrow} Event Log ({})", snapshot.log.len());
        if ui.add(egui::Button::new(title).frame(false)).clicked() {
            shell.event_log_open = !open;
        }
        if !open {
            return;
        }
        if snapshot.log.is_empty() {
            super::empty_state(ui, "No events yet.");
        } else {
            entries(ui, &snapshot.log);
        }
    });
}

fn entries(ui: &mut egui::Ui, log: &[LogEntry]) {
    let row_height = ui.text_style_height(&egui::TextStyle::Body) + 2.0;
    TableBuilder::new(ui)
        .striped(true)
        .auto_shrink(false)
        // The default minimum of 200 would push the strip open past its dragged height.
        .min_scrolled_height(0.0)
        .column(Column::exact(96.0))
        .column(Column::remainder())
        .body(|body| {
            body.rows(row_height, log.len(), |mut row| {
                let entry = log[log.len() - 1 - row.index()];
                row.col(|ui| {
                    ui.monospace(entry.date.to_string());
                });
                row.col(|ui| {
                    ui.label(describe(entry.interrupt));
                });
            });
        });
}

fn describe(interrupt: Interrupt) -> &'static str {
    match interrupt {
        Interrupt::NewYear => "A new year begins.",
    }
}
