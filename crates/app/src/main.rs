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
mod stress;
mod talks;
mod ui;

use std::process::ExitCode;

use app::{IronLedgerApp, Mode};

const USAGE: &str = "\
usage: app [--play <country> | --stress]

  --play <country>  a country of data/scenario.ron, such as france, or nobody
  --stress          ledgers of 500 rows and more, with frame times";

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let mode = match args[..] {
        [] => Mode::Campaign(None),
        ["--play", country] => Mode::Campaign(Some(country.to_owned())),
        ["--stress"] => Mode::Stress,
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match open_window(mode) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn open_window(mode: Mode) -> eframe::Result {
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
        Box::new(move |cc| Ok(Box::new(IronLedgerApp::new(cc, mode)?))),
    )
}
