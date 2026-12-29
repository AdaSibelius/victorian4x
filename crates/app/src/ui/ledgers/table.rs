//! A virtualized, sortable table: only the rows in sight are drawn.

use std::cmp::Ordering;

use defs::Measure;
use egui::{Align, Layout, RichText, Sense};
use egui_extras::{Column as Width, TableBuilder};

use crate::facts::Facts;
use crate::selection::Subject;
use crate::ui::view::View;

pub struct Column<R> {
    pub title: &'static str,
    pub width: f32,
    pub cell: Cell<R>,
}

/// How a column fills its cells. Functions, not closures, so that a table is a constant.
pub enum Cell<R> {
    Text(fn(Facts<'_>, &R) -> String),
    /// A name that selects what it names.
    Name(fn(Facts<'_>, &R) -> Option<(String, Subject)>),
    /// The only way for a number into a table. `None` leaves the cell empty.
    Number(fn(Facts<'_>, &R) -> Option<Measure>),
    /// Buttons and menus.
    Control(fn(&mut egui::Ui, &mut View<'_>, &R)),
}

impl<R> Column<R> {
    pub const fn new(title: &'static str, width: f32, cell: Cell<R>) -> Self {
        Self { title, width, cell }
    }
}

/// The column a table is sorted by, kept by egui between frames.
#[derive(Clone, Copy)]
struct Sort {
    column: usize,
    descending: bool,
}

fn row_height(ui: &egui::Ui) -> f32 {
    ui.spacing().interact_size.y + 2.0
}

/// Room for a table with all of its `rows` in sight, on a page that scrolls as a whole.
pub fn in_full(ui: &mut egui::Ui, rows: usize, add: impl FnOnce(&mut egui::Ui)) {
    let row = row_height(ui) + ui.spacing().item_spacing.y;
    let size = egui::vec2(ui.available_width(), (rows + 1) as f32 * row);
    ui.allocate_ui(size, add);
}

/// `subject` is what a row is about: a click on the row selects it, and the row of the selected
/// subject stands out.
pub fn show<R>(
    ui: &mut egui::Ui,
    view: &mut View<'_>,
    id: &str,
    columns: &[Column<R>],
    subject: fn(&R) -> Option<Subject>,
    mut rows: Vec<R>,
) {
    if rows.is_empty() {
        crate::ui::empty_state(ui, "Nothing to list.");
        return;
    }
    let sort_id = ui.id().with((id, "sort"));
    let mut sort: Option<Sort> = ui.data(|data| data.get_temp(sort_id)).flatten();
    if let Some(sort) = sort {
        let cell = &columns[sort.column].cell;
        rows.sort_by(|a, b| compare(view.facts, cell, a, b, sort.descending));
    }

    let height = row_height(ui);
    let selected = view.shell.selection.map(|selection| selection.subject);
    egui::ScrollArea::horizontal().id_salt(id).show(ui, |ui| {
        let mut table = TableBuilder::new(ui)
            .id_salt(id)
            .striped(true)
            .sense(Sense::click())
            .auto_shrink(false)
            .min_scrolled_height(0.0)
            .cell_layout(Layout::left_to_right(Align::Center));
        for column in columns {
            let width = Width::initial(column.width).at_least(36.0).clip(true);
            table = table.column(width.resizable(true));
        }
        table
            .header(height, |mut header| {
                for (index, column) in columns.iter().enumerate() {
                    header.col(|ui| title(ui, column, index, &mut sort));
                }
            })
            .body(|body| {
                body.rows(height, rows.len(), |mut row| {
                    let item = &rows[row.index()];
                    let subject = subject(item);
                    let highlighted = subject
                        .zip(selected)
                        .is_some_and(|(row_sub, sel)| sel.matches_row(view.facts, row_sub));
                    row.set_selected(highlighted);
                    for column in columns {
                        row.col(|ui| cell(ui, view, &column.cell, item));
                    }
                    if let Some(subject) = subject.filter(|_| row.response().clicked()) {
                        view.shell.select(subject);
                    }
                });
            });
    });
    ui.data_mut(|data| data.insert_temp(sort_id, sort));
}

/// A click sorts a column, a second one turns the order around, a third one undoes it.
fn title<R>(ui: &mut egui::Ui, column: &Column<R>, index: usize, sort: &mut Option<Sort>) {
    let text = RichText::new(column.title).strong();
    if matches!(column.cell, Cell::Control(_)) {
        ui.label(text);
        return;
    }
    let numeric = matches!(column.cell, Cell::Number(_));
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
    let response = if numeric {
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

fn cell<R>(ui: &mut egui::Ui, view: &mut View<'_>, cell: &Cell<R>, row: &R) {
    match cell {
        Cell::Text(text) => {
            ui.label(text(view.facts, row));
        }
        Cell::Name(name) => {
            if let Some((text, subject)) = name(view.facts, row) {
                view.name(ui, text, subject);
            }
        }
        Cell::Number(number) => {
            if let Some(measure) = number(view.facts, row) {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    view.number(ui, measure);
                });
            }
        }
        Cell::Control(control) => control(ui, view, row),
    }
}

/// Empty cells come last in either order.
fn compare<R>(facts: Facts<'_>, cell: &Cell<R>, a: &R, b: &R, descending: bool) -> Ordering {
    match cell {
        Cell::Text(text) => directed(text(facts, a).cmp(&text(facts, b)), descending),
        Cell::Name(name) => {
            let key = |row| name(facts, row).map(|(text, _)| text);
            present_first(key(a), key(b), descending, String::cmp)
        }
        Cell::Number(number) => {
            let key = |row| number(facts, row).and_then(|measure| facts.value(measure));
            present_first(key(a), key(b), descending, f64::total_cmp)
        }
        Cell::Control(_) => Ordering::Equal,
    }
}

fn present_first<T>(
    a: Option<T>,
    b: Option<T>,
    descending: bool,
    order: fn(&T, &T) -> Ordering,
) -> Ordering {
    match (a, b) {
        (Some(a), Some(b)) => directed(order(&a, &b), descending),
        (a, b) => b.is_some().cmp(&a.is_some()),
    }
}

fn directed(order: Ordering, descending: bool) -> Ordering {
    if descending {
        order.reverse()
    } else {
        order
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell as Counter;
    use std::sync::Arc;

    use defs::{Date, Defs, TickSpeed};
    use runner::Projector;
    use sim::World;

    use super::*;
    use crate::shell::ShellState;

    thread_local! {
        static DRAWN: Counter<usize> = const { Counter::new(0) };
    }

    #[test]
    fn only_the_rows_in_sight_are_drawn() {
        const COLUMNS: [Column<u32>; 1] = [Column::new(
            "Row",
            100.0,
            Cell::Text(|_, row| {
                DRAWN.set(DRAWN.get() + 1);
                row.to_string()
            }),
        )];
        let defs = Arc::new(Defs::empty(Date::CAMPAIGN_START));
        let world = World::new(Arc::clone(&defs), 0);
        let snapshot = Projector::default().snapshot(&world, TickSpeed::Pause, None);
        let mut shell = ShellState::default();
        let mut view = View {
            facts: Facts {
                defs: &defs,
                snapshot: &snapshot,
            },
            shell: &mut shell,
            commands: &mut Vec::new(),
        };
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
        let input = egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        };
        let _ = egui::Context::default().run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let rows = (0..10_000).collect();
                show(ui, &mut view, "rows", &COLUMNS, |_| None, rows);
            });
        });
        // A row is at least 18 points high, so 300 points hold fewer than 20.
        let drawn = DRAWN.get();
        assert!((1..100).contains(&drawn), "{drawn} rows were drawn");
    }
}
