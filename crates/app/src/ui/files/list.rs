//! The list of saves in both dialogs.

use egui::{RichText, ScrollArea, Ui};

use super::when;
use crate::files::FileDesk;
use crate::saves::{Content, SaveEntry};
use crate::ui::rows::{self, Cell};

// The longest reason why a save cannot be loaded fits in these three.
const COUNTRY: f32 = 128.0;
const MAP: f32 = 150.0;
const DATE: f32 = 150.0;
const WRITTEN: f32 = 150.0;
const SIZE: f32 = 80.0;
const MOST_ROWS: f32 = 12.0;

/// Returns the name of the save that was clicked.
pub fn show(
    ui: &mut Ui,
    desk: &FileDesk,
    chosen: Option<&str>,
    is_listed: impl Fn(&SaveEntry) -> bool,
) -> Option<String> {
    let saves: Vec<_> = desk.saves.iter().filter(|save| is_listed(save)).collect();
    if let Some(reason) = &desk.list_problem {
        let text = format!("The saves cannot be listed: {reason}.");
        ui.colored_label(ui.visuals().error_fg_color, text);
        return None;
    }
    if saves.is_empty() {
        ui.weak("No saves yet.");
        return None;
    }
    let name = rows::width(ui) - COUNTRY - MAP - DATE - WRITTEN - SIZE;
    let end = |title: &str, width| Cell {
        align: egui::Align::Max,
        ..Cell::name(title, width)
    };
    let titles = [
        Cell::name("Name", name),
        Cell::name("Country", COUNTRY),
        Cell::name("Map", MAP),
        end("Date in game", DATE),
        end("Saved", WRITTEN),
        end("Size", SIZE),
    ];
    ui.spacing_mut().item_spacing.y = 0.0;
    rows::titles(ui, titles);
    let mut clicked = None;
    ScrollArea::vertical()
        .max_height(MOST_ROWS * rows::HEIGHT)
        .auto_shrink([false, true])
        .show_rows(ui, rows::HEIGHT, saves.len(), |ui, visible| {
            for index in visible {
                let save = saves[index];
                let is_chosen = chosen == Some(save.name.as_str());
                let cells = cells(ui, save, name);
                let response = rows::row(ui, index, is_chosen, cells);
                if response.clicked() {
                    clicked = Some(save.name.clone());
                }
            }
        });
    clicked
}

fn cells(ui: &Ui, save: &SaveEntry, name: f32) -> Vec<Cell> {
    let mut cells = vec![Cell::name(&save.name, name)];
    match &save.content {
        Content::Campaign(summary) => cells.extend([
            Cell::name(&summary.country, COUNTRY),
            Cell::name(summary.map.name(), MAP),
            Cell::number(summary.date.to_string(), DATE),
        ]),
        Content::Unknown => {
            let text = RichText::new("Reading…").weak();
            cells.push(Cell::name(text, COUNTRY + MAP + DATE));
        }
        Content::Unreadable(reason) => {
            let amber = ui.visuals().warn_fg_color;
            let text = RichText::new(reason.to_string()).color(amber);
            cells.push(Cell::name(text, COUNTRY + MAP + DATE));
        }
    }
    cells.push(Cell::number(when::written(save.written), WRITTEN));
    cells.push(Cell::number(size(save.bytes), SIZE));
    cells
}

fn size(bytes: u64) -> String {
    let megabytes = bytes as f64 / 1e6;
    if megabytes < 9.95 {
        // Nothing is so small that it takes no room.
        format!("{:.1} MB", megabytes.max(0.1))
    } else {
        format!("{megabytes:.0} MB")
    }
}
