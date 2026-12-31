//! The title of a column, which sorts the table by it.

use egui::{Align, Layout, RichText};

use super::order::Sort;
use super::{Cell, Column};

/// A click sorts a column, a second one turns the order around, a third one undoes it.
pub fn show<R>(ui: &mut egui::Ui, column: &Column<R>, index: usize, sort: &mut Option<Sort>) {
    let text = RichText::new(column.title).strong();
    if matches!(column.cell, Cell::Control(_)) {
        ui.label(text);
        return;
    }
    let is_right = matches!(column.cell, Cell::Number(_));
    let numeric = is_right || matches!(column.cell, Cell::Extent(_));
    let descending = sort.filter(|sort| sort.column == index);
    let descending = descending.map(|sort| sort.descending);
    let mark = match descending {
        None => "",
        Some(true) => " ⏷",
        Some(false) => " ⏶",
    };
    let text = RichText::new(format!("{}{mark}", column.title)).strong();
    let button = |ui: &mut egui::Ui| {
        ui.add(egui::Button::new(text).frame(false))
            .on_hover_text(format!("Sort by {}", column.title.to_lowercase()))
    };
    let response = if is_right {
        ui.with_layout(Layout::right_to_left(Align::Center), button)
            .inner
    } else {
        button(ui)
    };
    if response.clicked() {
        // Numbers start with the largest, names with A.
        *sort = match descending {
            None => Some(numeric),
            Some(now) if now == numeric => Some(!numeric),
            Some(_) => None,
        }
        .map(|descending| Sort {
            column: index,
            descending,
        });
    }
}
