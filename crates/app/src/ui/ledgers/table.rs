//! A virtualized, sortable table: only the rows in sight are drawn.

mod order;
mod title;
pub mod widths;

use defs::Measure;
use egui::{Align, Layout, Sense};
use egui_extras::{Column as Width, TableBuilder};

use super::kept;
use crate::facts::Facts;
use crate::selection::Subject;
use crate::ui::view::View;
use order::Sort;

pub struct Column<R> {
    pub title: &'static str,
    pub width: f32,
    pub cell: Cell<R>,
}

/// The names in a cell, and what the first of them selects.
type Named<'a> = Option<(Vec<&'a str>, Subject)>;

/// How a column fills its cells. Functions, not closures, so that a table is a constant.
pub enum Cell<R> {
    Text(fn(Facts<'_>, &R) -> String),
    /// A name that selects what it names.
    Name(fn(Facts<'_>, &R) -> Option<(String, Subject)>),
    /// Several names, of which there is only room for the first. The pointer shows them all.
    Names(for<'a> fn(Facts<'a>, &R) -> Named<'a>),
    /// The only way for a number into a table. `None` leaves the cell empty.
    Number(fn(Facts<'_>, &R) -> Option<Measure>),
    /// A total in words, sorted by what it amounts to.
    Extent(fn(&R) -> &Extent),
    /// Something to click that is sorted by its title.
    Titled(fn(&R) -> &str, fn(&mut egui::Ui, &mut View<'_>, &R)),
    /// Buttons and menus.
    Control(fn(&mut egui::Ui, &mut View<'_>, &R)),
}

/// How far something goes, such as "71 of 102 buildings". Not a number with a derivation, so the
/// rows behind it have to hold the numbers that add up to it (ADR-073).
pub struct Extent {
    pub text: String,
    pub amount: f64,
}

/// Which rows stand out.
pub enum Marks<'a, R> {
    /// Those about the selected subject. A click on a row selects its own.
    Subjects(fn(&R) -> Option<Subject>),
    These(&'a dyn Fn(&R) -> bool),
}

impl<R> Column<R> {
    pub const fn new(title: &'static str, width: f32, cell: Cell<R>) -> Self {
        Self { title, width, cell }
    }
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
pub fn show<R: Sync>(
    ui: &mut egui::Ui,
    view: &mut View<'_>,
    id: &str,
    columns: &[Column<R>],
    subject: fn(&R) -> Option<Subject>,
    rows: Vec<R>,
) {
    let table = Table {
        id,
        list: None,
        columns,
        marks: Marks::Subjects(subject),
    };
    table.show(ui, view, &rows);
}

pub struct Table<'a, R> {
    /// Keeps the widths and the order of the columns.
    pub id: &'a str,
    /// Tells apart the lists that share this table, such as the places of one good and those of
    /// another. Each starts at its top, and keeps its order until the next snapshot.
    pub list: Option<egui::Id>,
    pub columns: &'a [Column<R>],
    pub marks: Marks<'a, R>,
}

impl<R: Sync> Table<'_, R> {
    pub fn show(&self, ui: &mut egui::Ui, view: &mut View<'_>, rows: &[R]) {
        if rows.is_empty() {
            crate::ui::empty_state(ui, "Nothing to list.");
            return;
        }
        let sort_id = ui.id().with((self.id, "sort"));
        let mut sort: Option<Sort> = ui.data(|data| data.get_temp(sort_id)).flatten();
        let facts = view.facts;
        let order = sort.map(|sort| {
            let cell = &self.columns[sort.column].cell;
            let order = || order::order(facts, cell, rows, sort.descending);
            match self.list {
                Some(list) => {
                    let id = sort_id.with("order");
                    kept::once(ui, facts, id, (list, sort, rows.len()), order)
                }
                None => order().into(),
            }
        });
        let row_at = |index: usize| &rows[order.as_ref().map_or(index, |order| order[index])];

        let height = row_height(ui);
        let is_new = self.is_new(ui);
        egui::ScrollArea::horizontal()
            .id_salt(self.id)
            .show(ui, |ui| {
                let mut table = TableBuilder::new(ui)
                    .id_salt(self.id)
                    .striped(true)
                    .sense(Sense::click())
                    .auto_shrink(false)
                    .min_scrolled_height(0.0)
                    .cell_layout(Layout::left_to_right(Align::Center));
                if is_new {
                    table = table.vertical_scroll_offset(0.0);
                }
                for column in self.columns {
                    let width = Width::initial(column.width).at_least(36.0).clip(true);
                    table = table.column(width.resizable(true));
                }
                table
                    .header(height, |mut header| {
                        for (index, column) in self.columns.iter().enumerate() {
                            header.col(|ui| title::show(ui, column, index, &mut sort));
                        }
                    })
                    .body(|body| {
                        body.rows(height, rows.len(), |mut row| {
                            let item = row_at(row.index());
                            row.set_selected(self.stands_out(view, item));
                            for column in self.columns {
                                row.col(|ui| cell(ui, view, &column.cell, item));
                            }
                            let clicked = row.response().clicked();
                            if let Marks::Subjects(subject) = &self.marks {
                                if let Some(subject) = subject(item).filter(|_| clicked) {
                                    view.shell.select(subject);
                                }
                            }
                        });
                    });
            });
        ui.data_mut(|data| data.insert_temp(sort_id, sort));
    }

    fn stands_out(&self, view: &View<'_>, row: &R) -> bool {
        match &self.marks {
            Marks::Subjects(subject) => subject(row)
                .zip(view.shell.selection)
                .is_some_and(|(row, chosen)| chosen.subject.matches_row(view.facts, row)),
            Marks::These(stands_out) => stands_out(row),
        }
    }

    /// Whether another list was shown here before.
    fn is_new(&self, ui: &egui::Ui) -> bool {
        let id = ui.id().with((self.id, "list"));
        let before: Option<egui::Id> = ui.data(|data| data.get_temp(id));
        if let Some(list) = self.list {
            ui.data_mut(|data| data.insert_temp(id, list));
        }
        before.is_some() && before != self.list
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
        Cell::Names(names) => {
            if let Some((names, subject)) = names(view.facts, row) {
                let link = view.link_to(ui, first_of(&names).into(), subject);
                if names.len() > 1 {
                    link.on_hover_text(names.join(", "));
                }
            }
        }
        Cell::Number(number) => {
            if let Some(measure) = number(view.facts, row) {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    view.number(ui, measure);
                });
            }
        }
        Cell::Extent(extent) => {
            ui.label(&extent(row).text);
        }
        Cell::Titled(_, control) | Cell::Control(control) => control(ui, view, row),
    }
}

fn first_of(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [only] => (*only).to_owned(),
        [first, others @ ..] => format!("{first} +{}", others.len()),
    }
}

#[cfg(test)]
mod tests;
