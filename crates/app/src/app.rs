//! Per-frame loop: read the latest snapshot, draw the shell or the start screen, send the resulting
//! commands.

use std::sync::Arc;
use std::time::Instant;

use anyhow::Context as _;

use crate::args::Mode;
use crate::audio::AudioEngine;
use crate::campaign::{Campaign, Setup};
use crate::facts::Facts;
use crate::files::FileDesk;
use crate::perf::FrameTimeOverlay;
use crate::saves::{SaveFolder, Wake};
use crate::session::Session;
use crate::shell::ShellState;
use crate::start::StartScreen;
use crate::{stress, ui};

pub struct IronLedgerApp {
    session: Session,
    start: StartScreen,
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
        let wake: Wake = Arc::new(move || ctx.request_repaint());
        let start = StartScreen::load()
            .context("loading the game data; start Iron Ledger from its project folder")?;
        let (campaign, mut shell) = launch(mode, &start, &wake)?;
        let folder = SaveFolder::of_this_user()?;
        shell.files = FileDesk {
            folder: folder.short_path(),
            ..FileDesk::default()
        };
        let session =
            Session::new(folder, campaign, wake).context("starting the thread of saves")?;
        Ok(Self {
            session,
            start,
            shell,
            audio: AudioEngine::new(),
            overlay,
        })
    }
}

/// The campaign that the arguments ask for, and what is open in it.
pub fn launch(
    mode: Mode,
    start: &StartScreen,
    wake: &Wake,
) -> anyhow::Result<(Option<Campaign>, ShellState)> {
    let mut defs = Arc::clone(&start.chosen().defs);
    let mut shell = ShellState::default();
    let (seed, is_kept) = match mode {
        Mode::StartScreen => return Ok((None, shell)),
        Mode::Campaign { country, seed } => {
            if let Some(country) = country {
                Arc::make_mut(&mut defs).scenario.choose_player(&country)?;
            }
            (seed, true)
        }
        Mode::Stress { seed } => {
            shell = stress::shell(&defs);
            defs = Arc::new(stress::enlarge(Arc::unwrap_or_clone(defs)));
            (seed, false)
        }
    };
    let player = defs.scenario.player;
    let world = Setup { defs, player, seed }.world();
    let wake = Arc::clone(wake);
    let mut campaign = Campaign::run(world, move || wake())?;
    campaign.is_kept = is_kept;
    Ok((Some(campaign), shell))
}

impl eframe::App for IronLedgerApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let now = Instant::now();
        if self.session.update(&mut self.shell.files, now) {
            self.shell.start_over();
            self.audio.start_over();
        }
        match &mut self.session.campaign {
            Some(campaign) => {
                let snapshot = campaign.snapshot();
                self.shell.sim_stopped = campaign.has_crashed();
                let defs = Arc::clone(&campaign.defs);
                let facts = Facts {
                    defs: &defs,
                    snapshot: &snapshot,
                };
                for command in ui::show(ctx, &mut self.shell, facts) {
                    if campaign.send(command).is_err() {
                        self.shell.sim_stopped = true;
                    }
                }
                // After the shell has noticed new problems.
                let started = self.shell.problems.started();
                self.audio.update(facts, started, self.shell.audio_muted);
            }
            None => ui::show_start(ctx, &mut self.start, &mut self.shell.files),
        }
        // Nothing else wakes a paused window.
        if let Some(due) = self.session.next_autosave() {
            ctx.request_repaint_after(due.saturating_duration_since(now));
        }
        if !self.shell.files.requests.is_empty() {
            ctx.request_repaint();
        }
        self.overlay
            .show(ctx, self.shell.overlay_open, frame.info().cpu_usage);
    }

    /// Also after ⌘Q, which closes no window first.
    fn on_exit(&mut self) {
        if let Err(error) = self.session.close() {
            eprintln!("error: the campaign was not saved: {error}");
        }
    }
}
