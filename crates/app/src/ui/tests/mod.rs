//! Runs the real shell headlessly with synthetic input.

mod alerts;
mod budget;
mod capture;
mod companies;
mod diplomacy;
mod drawn;
mod earth_ledgers;
pub(super) mod earth_map;
pub(in crate::ui) mod figures;
mod files;
mod first_weeks;
mod fleets;
mod forces;
mod grouped;
mod inspector;
mod layout;
mod ledgers;
mod livings;
mod map;
mod map_labels;
mod movement;
mod orders;
mod politics;
mod problems;
mod shell;
mod sparkline;
mod start;
mod stress;
mod untraded;
mod ux;
mod wording;

use std::path::Path;
use std::sync::{Arc, LazyLock};

use defs::{Command, Date, Defs, Snapshot, TickSpeed, WorldCommand};
use egui::{pos2, Event, Modifiers, Pos2, RawInput, Rect, Vec2};
use runner::Projector;
use sim::World;

use super::show;
use crate::facts::Facts;
use crate::shell::{DockSide, ShellState};
use drawn::{Drawn, Text};

static CHANNEL_1836: LazyLock<Arc<Defs>> = LazyLock::new(|| {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/north_atlantic");
    Arc::new(defs::load_defs(&data).expect("the shipped data is valid"))
});

/// The shipped scenario with rivals who do nothing, for what is about the player alone.
static QUIET_1836: LazyLock<Arc<Defs>> = LazyLock::new(|| {
    let mut defs = Defs::clone(&CHANNEL_1836);
    defs.ai.enabled = false;
    Arc::new(defs)
});

/// Twenty weeks into the shipped scenario.
static CAMPAIGN: LazyLock<Snapshot> = LazyLock::new(|| campaign(&[]));

/// The shipped scenario after twenty weeks, with `orders` given on the first day.
fn campaign(orders: &[WorldCommand]) -> Snapshot {
    let mut world = World::new(Arc::clone(&CHANNEL_1836), 42);
    for order in orders {
        world.submit(*order).expect("the order is valid");
    }
    watched(world, 140)
}

/// What the runner would publish after `days`.
fn watched(mut world: World, days: usize) -> Snapshot {
    let mut projector = Projector::default();
    for _ in 0..days {
        world.tick_day();
        projector.day_passed(&world);
    }
    projector.snapshot(&world, TickSpeed::Pause, None)
}

/// A window with the shell in it.
struct Window {
    ctx: egui::Context,
    size: Vec2,
    shell: ShellState,
    defs: Arc<Defs>,
    snapshot: Snapshot,
}

impl Window {
    /// Large enough to show every column and most rows.
    fn new(snapshot: Snapshot, shell: ShellState) -> Self {
        Self {
            ctx: egui::Context::default(),
            size: egui::vec2(3200.0, 1600.0),
            shell,
            defs: Arc::clone(&CHANNEL_1836),
            snapshot,
        }
    }

    /// The smallest window there is, before a world without content, `years` after its start.
    fn small(shell: ShellState, years: usize) -> Self {
        let defs = Arc::new(Defs::empty(Date::CAMPAIGN_START));
        let world = World::new(Arc::clone(&defs), 0);
        Self {
            size: super::MIN_WINDOW_SIZE,
            defs,
            ..Self::new(watched(world, years * 366), shell)
        }
    }

    /// High enough for all of a page that scrolls.
    fn tall(mut self) -> Self {
        self.size.y *= 2.0;
        self.shell.dock_side = DockSide::Beside;
        self
    }

    fn facts(&self) -> Facts<'_> {
        Facts {
            defs: &self.defs,
            snapshot: &self.snapshot,
        }
    }

    /// Draw one frame in which `events` arrive.
    fn frame(&mut self, events: Vec<Event>) -> Drawn {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            events,
            ..Default::default()
        };
        let facts = Facts {
            defs: &self.defs,
            snapshot: &self.snapshot,
        };
        let mut drawn = Drawn::default();
        let output = self.ctx.run(input, |ctx| {
            drawn.commands = show(ctx, &mut self.shell, facts);
            drawn.map = ctx.available_rect().size();
        });
        drawn.read(&output.shapes);
        drawn
    }

    /// The window once nothing moves any more.
    fn settled(&mut self) -> Drawn {
        // Panels slide open over several frames, and egui measures some widgets before it shows
        // them.
        for _ in 0..12 {
            self.frame(Vec::new());
        }
        self.frame(Vec::new())
    }

    /// Click the text `label` as a mouse would, returning the commands it caused.
    fn click(&mut self, label: &str) -> Vec<Command> {
        let position = self.settled().position(label);
        self.click_at(position)
    }

    fn click_at(&mut self, position: Pos2) -> Vec<Command> {
        let frames = click_at(position).into_iter();
        frames
            .flat_map(|event| self.frame(vec![event]).commands)
            .collect()
    }

    /// Drag from `start` to the right. Returns what was ordered on the way, and on letting go.
    fn drag(&mut self, start: Pos2, points: u8) -> [Vec<Command>; 2] {
        let at = |x: u8| start + egui::vec2(x.into(), 0.0);
        self.frame(vec![Event::PointerMoved(start)]);
        let mut on_the_way = self.frame(vec![button(start, true)]).commands;
        for x in (5..=points).step_by(5) {
            on_the_way.extend(self.frame(vec![Event::PointerMoved(at(x))]).commands);
        }
        [
            on_the_way,
            self.frame(vec![button(at(points), false)]).commands,
        ]
    }

    /// Draw a frame with the pointer away from everything.
    fn look_away(&mut self) -> Drawn {
        self.frame(vec![Event::PointerMoved(pos2(1.0, 1.0))]);
        self.settled()
    }
}

/// One event for each frame.
fn click_at(position: Pos2) -> [Event; 3] {
    [
        Event::PointerMoved(position),
        button(position, true),
        button(position, false),
    ]
}

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}
