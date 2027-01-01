//! Rows of plain text, for what is no part of a running campaign: saves, and the countries on the
//! start screen. Nothing here has a derivation, so no number is a link, unlike in the ledgers.

use egui::{Align, Label, Layout, Rect, Response, RichText, Sense, Ui, UiBuilder};

pub struct Cell {
    pub text: RichText,
    pub width: f32,
    pub align: Align,
}

impl Cell {
    pub fn name(text: impl Into<RichText>, width: f32) -> Self {
        Self {
            text: text.into(),
            width,
            align: Align::Min,
        }
    }

    pub fn number(text: impl Into<String>, width: f32) -> Self {
        Self {
            text: RichText::new(text).monospace(),
            width,
            align: Align::Max,
        }
    }
}

const GAP: f32 = 8.0;

/// The same for the titles and for every row.
pub const HEIGHT: f32 = 25.0;

/// What the columns share. The scroll bar stands to the right of them.
pub fn width(ui: &Ui) -> f32 {
    ui.available_width() - ui.spacing().scroll.allocated_width()
}

/// The titles of the columns. Each has the width and the side of the cells below it.
pub fn titles(ui: &mut Ui, cells: impl IntoIterator<Item = Cell>) {
    let (area, _) = allocate(ui, Sense::hover());
    let strong = ui.visuals().strong_text_color();
    write(ui, area, cells, Some(strong));
    let line = ui.visuals().widgets.noninteractive.bg_stroke;
    ui.painter().hline(area.x_range(), area.bottom(), line);
}

/// `index` stripes the rows. The chosen one stands out as buttons do.
pub fn row(
    ui: &mut Ui,
    index: usize,
    is_chosen: bool,
    cells: impl IntoIterator<Item = Cell>,
) -> Response {
    let (area, response) = allocate(ui, Sense::click());
    let visuals = ui.visuals();
    let fill = if is_chosen {
        Some(visuals.selection.bg_fill)
    } else if response.hovered() {
        Some(visuals.widgets.hovered.weak_bg_fill)
    } else {
        (index % 2 == 1).then_some(visuals.faint_bg_color)
    };
    let color = is_chosen.then(|| visuals.strong_text_color());
    if let Some(fill) = fill {
        ui.painter().rect_filled(area, 0.0, fill);
    }
    write(ui, area, cells, color);
    response
}

fn allocate(ui: &mut Ui, sense: Sense) -> (Rect, Response) {
    ui.allocate_exact_size(egui::vec2(ui.available_width(), HEIGHT), sense)
}

/// `color` goes before that of the text.
fn write(
    ui: &mut Ui,
    area: Rect,
    cells: impl IntoIterator<Item = Cell>,
    color: Option<egui::Color32>,
) {
    let mut left = area.left();
    for cell in cells {
        let size = egui::vec2(cell.width, area.height());
        let place = Rect::from_min_size(egui::pos2(left, area.top()), size);
        left += cell.width;
        let layout = match cell.align {
            Align::Max => Layout::right_to_left(Align::Center),
            _ => Layout::left_to_right(Align::Center),
        };
        let place = place.shrink2(egui::vec2(GAP, 0.0));
        let mut ui = ui.new_child(UiBuilder::new().max_rect(place).layout(layout));
        let text = match color {
            Some(color) => cell.text.color(color),
            None => cell.text,
        };
        ui.add(Label::new(text).truncate().selectable(false));
    }
}
