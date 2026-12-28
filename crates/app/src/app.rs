//! Per-frame loop: read the latest snapshot, draw the shell, send the resulting commands.

use std::sync::Arc;

use anyhow::Context as _;
use defs::{Date, Defs};
use runner::Runner;
use sim::World;

use crate::perf::FrameTimeOverlay;
use crate::shell::ShellState;
use crate::ui;

pub struct IronLedgerApp {
    runner: Runner,
    shell: ShellState,
    overlay: FrameTimeOverlay,
}

impl IronLedgerApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> anyhow::Result<Self> {
        ui::use_dark_theme(&cc.egui_ctx);
        let gpu = cc
            .wgpu_render_state
            .as_ref()
            .context("the window has no wgpu renderer")?;
        let overlay =
            FrameTimeOverlay::new(gpu.device.clone()).context("starting the GPU timer thread")?;
        let ctx = cc.egui_ctx.clone();
        let world = World::new(Arc::new(Defs::empty(Date::CAMPAIGN_START)), 0);
        let runner = Runner::spawn(world, move || {
            ctx.request_repaint();
        })
        .context("starting the simulation thread")?;
        Ok(Self {
            runner,
            shell: ShellState::default(),
            overlay,
        })
    }
}

impl eframe::App for IronLedgerApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let snapshot = self.runner.snapshot();
        for command in ui::show(ctx, &mut self.shell, &snapshot) {
            if self.runner.send(command).is_err() {
                self.shell.sim_stopped = true;
            }
        }
        self.overlay
            .show(ctx, self.shell.overlay_open, frame.info().cpu_usage);
    }
}
