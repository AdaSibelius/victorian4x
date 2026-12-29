//! Native macOS egui/eframe presentation shell for Iron Ledger.

mod alerts;
mod app;
mod audio;
mod designer;
mod facts;
mod history;
mod negotiation;
mod perf;
mod selection;
mod shell;
mod ui;

use app::IronLedgerApp;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default()
            .with_title("Iron Ledger")
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size(ui::MIN_WINDOW_SIZE),
        ..Default::default()
    };
    eframe::run_native(
        "Iron Ledger",
        options,
        Box::new(|cc| Ok(Box::new(IronLedgerApp::new(cc)?))),
    )
}
