//! Per-frame loop: read the latest snapshot, draw the shell, send the resulting commands.

use std::path::Path;
use std::sync::Arc;

use anyhow::Context as _;
use defs::Defs;
use runner::Runner;
use sim::World;

use crate::audio::AudioEngine;
use crate::facts::Facts;
use crate::perf::FrameTimeOverlay;
use crate::shell::ShellState;
use crate::{stress, ui};

/// Relative to the folder the game is started from, as in the CLI.
const DATA: &str = "data";
/// Every campaign is the same until the player can start one with a seed of their own.
const SEED: u64 = 42;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    /// With this country for the player, instead of the one that the scenario suggests.
    Campaign(Option<String>),
    /// See [`stress`].
    Stress,
}

pub struct IronLedgerApp {
    defs: Arc<Defs>,
    runner: Runner,
    shell: ShellState,
    audio: AudioEngine,
    overlay: FrameTimeOverlay,
}

impl IronLedgerApp {
    pub fn new(cc: &eframe::CreationContext<'_>, mode: Mode) -> anyhow::Result<Self> {
        ui::use_theme(&cc.egui_ctx);
        let gpu = cc
            .wgpu_render_state
            .as_ref()
            .context("the window has no wgpu renderer")?;
        let overlay =
            FrameTimeOverlay::new(gpu.device.clone()).context("starting the GPU timer thread")?;
        let ctx = cc.egui_ctx.clone();
        let mut defs = defs::load_defs(Path::new(DATA))
            .context("loading the game data; start Iron Ledger from its project folder")?;
        let (defs, shell) = match mode {
            Mode::Campaign(chosen) => {
                if let Some(country) = chosen {
                    defs.scenario.choose_player(&country)?;
                }
                (defs, ShellState::default())
            }
            Mode::Stress => {
                let shell = stress::shell(&defs);
                (stress::enlarge(defs), shell)
            }
        };
        let defs = Arc::new(defs);
        let world = World::new(Arc::clone(&defs), SEED);
        let runner = Runner::spawn(world, move || {
            ctx.request_repaint();
        })
        .context("starting the simulation thread")?;
        Ok(Self {
            defs,
            runner,
            shell,
            audio: AudioEngine::new(),
            overlay,
        })
    }
}

impl eframe::App for IronLedgerApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let snapshot = self.runner.snapshot();
        self.shell.sim_stopped = self.runner.has_crashed();
        let facts = Facts {
            defs: &self.defs,
            snapshot: &snapshot,
        };
        for command in ui::show(ctx, &mut self.shell, facts) {
            if self.runner.send(command).is_err() {
                self.shell.sim_stopped = true;
            }
        }
        // After the shell has noticed new problems.
        let started = self.shell.problems.started();
        self.audio.update(facts, started, self.shell.audio_muted);
        self.overlay
            .show(ctx, self.shell.overlay_open, frame.info().cpu_usage);
    }
}
