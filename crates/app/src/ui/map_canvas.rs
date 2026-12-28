//! Persistent schematic map canvas. Always drawn, whatever else is open.

use egui::{pos2, Align2, FontId, Sense, Stroke};

use crate::shell::ShellState;

const GRID_SPACING: f32 = 48.0;

pub fn show(ctx: &egui::Context, shell: &ShellState) {
    puffin::profile_function!();
    let fill = ctx.style().visuals.extreme_bg_color;
    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(fill))
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
            let painter = ui.painter_at(rect);
            let visuals = ui.visuals();

            let grid = Stroke::new(1.0_f32, visuals.widgets.noninteractive.bg_fill);
            for column in 1..=(rect.width() / GRID_SPACING) as u32 {
                painter.vline(
                    rect.left() + column as f32 * GRID_SPACING,
                    rect.y_range(),
                    grid,
                );
            }
            for row in 1..=(rect.height() / GRID_SPACING) as u32 {
                painter.hline(rect.x_range(), rect.top() + row as f32 * GRID_SPACING, grid);
            }

            let font = FontId::proportional(14.0);
            let color = visuals.weak_text_color();
            let corner = pos2(rect.left() + 12.0, rect.top() + 10.0);
            let lens = format!("Lens: {}", shell.lens.label());
            painter.text(corner, Align2::LEFT_TOP, lens, font.clone(), color);
            let text = "No map loaded";
            painter.text(rect.center(), Align2::CENTER_CENTER, text, font, color);
        });
}
