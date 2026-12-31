//! Panels side by side, and the lines in them.

use egui::{Align, Layout, UiBuilder};

use crate::ui::view::View;

type Panel<'a> = &'a mut dyn FnMut(&mut egui::Ui, &mut View<'_>);

/// Two panels side by side that scroll on their own.
pub fn halves(
    ui: &mut egui::Ui,
    view: &mut View<'_>,
    mut left: impl FnMut(&mut egui::Ui, &mut View<'_>),
    mut right: impl FnMut(&mut egui::Ui, &mut View<'_>),
) {
    // Columns reach down to the edge of their `Ui`. Without one of their own that would be the
    // edge of the lower half, where they would take its clicks.
    let space = UiBuilder::new().max_rect(ui.available_rect_before_wrap());
    let panels: [(&str, Panel<'_>); 2] = [("left", &mut left), ("right", &mut right)];
    ui.scope_builder(space, |ui| {
        ui.columns(2, |columns| {
            for (ui, (id, panel)) in columns.iter_mut().zip(panels) {
                let area = egui::ScrollArea::vertical().id_salt(id).auto_shrink(false);
                area.show(ui, |ui| {
                    // Numbers at the end of one panel stand clear of names in the next.
                    let margin = egui::Margin {
                        right: 12,
                        ..Default::default()
                    };
                    egui::Frame::new()
                        .inner_margin(margin)
                        .show(ui, |ui| panel(ui, view));
                });
            }
        });
    });
}

/// A line of a panel. `add` fills it from the right; what it adds last takes the space that is
/// left.
pub fn line(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), add);
}

/// The start of a [`line`], added last.
pub fn start<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) {
    ui.with_layout(Layout::left_to_right(Align::Center), add);
}
