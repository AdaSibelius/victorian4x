//! One row for each group of rows, and the way into a group and back.

use egui::{Align, Button, Layout, RichText};

use super::table::{Cell, Column, Extent};
use crate::shell::Opens;
use crate::ui::view::View;

/// Many rows in one. `D` is what else a screen says about them: figures of one row that stands
/// for the others, since a figure of all would need a measure of its own.
pub struct Group<K, D> {
    pub title: String,
    pub extent: Extent,
    /// `None` when there is nothing more to list.
    pub opens: Option<K>,
    pub details: D,
}

impl<K: Opens, D> Group<K, D> {
    pub const fn title(name: &'static str, width: f32) -> Column<Self> {
        Column::new(name, width, Cell::Titled(|group| &group.title, title))
    }

    pub const fn extent(name: &'static str, width: f32) -> Column<Self> {
        Column::new(name, width, Cell::Extent(|group| &group.extent))
    }
}

fn title<K: Opens, D>(ui: &mut egui::Ui, view: &mut View<'_>, group: &Group<K, D>) {
    match group.opens {
        Some(opens) => open_button(ui, view, format!("⏵ {}", group.title).into(), opens),
        None => {
            ui.label(&group.title);
        }
    }
}

pub fn open_button<K: Opens>(ui: &mut egui::Ui, view: &mut View<'_>, text: RichText, opens: K) {
    let button = ui.add(Button::new(text).frame(false).truncate());
    if button.on_hover_text("List them one by one").clicked() {
        *K::slot(view.shell) = Some(opens);
    }
}

/// Buttons to the lists that this one was opened from, the outermost first, and its own title.
pub fn way_back<K: Opens>(
    ui: &mut egui::Ui,
    view: &mut View<'_>,
    back: &[(&str, Option<K>)],
    title: &str,
) {
    for (name, to) in back {
        if ui.button(format!("⏴ {name}")).clicked() {
            *K::slot(view.shell) = *to;
        }
    }
    ui.strong(title);
}

/// What to group by, at the right end of the row. Returns the choice when it changes.
pub fn choice<B: Copy + PartialEq>(
    ui: &mut egui::Ui,
    now: B,
    options: &[(B, &'static str)],
) -> Option<B> {
    let mut chosen = now;
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        for (option, name) in options.iter().rev() {
            ui.selectable_value(&mut chosen, *option, *name);
        }
        ui.weak("Group by");
    });
    (chosen != now).then_some(chosen)
}

/// The first of the rows with the least and the first with the most. Those without a value count
/// as more than the least and less than the most.
pub fn ends<R: Copy>(rows: &[R], value: impl Fn(&R) -> Option<f64>) -> [R; 2] {
    let mut rows = rows.iter().map(|row| (*row, value(row)));
    let first = rows.next().expect("a group has rows");
    let (mut least, mut most) = (first, first);
    for row in rows {
        if row
            .1
            .is_some_and(|value| least.1.is_none_or(|known| value < known))
        {
            least = row;
        }
        if row
            .1
            .is_some_and(|value| most.1.is_none_or(|known| value > known))
        {
            most = row;
        }
    }
    [least.0, most.0]
}
