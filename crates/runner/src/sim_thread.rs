//! The loop that owns the world: apply commands, tick when due, publish.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

use arc_swap::ArcSwap;
use crossbeam_channel::{Receiver, RecvTimeoutError};
use defs::{Command, Snapshot, TickSpeed};
use sim::World;

use crate::pacing::Pacer;

/// The latest snapshot, plus whether the UI has read it. An unread snapshot always has an
/// `on_publish` call behind it; otherwise a fast run could wait for a UI that was never woken.
pub(crate) struct Published {
    snapshot: ArcSwap<Snapshot>,
    read: AtomicBool,
}

impl Published {
    pub(crate) fn new(snapshot: Snapshot) -> Self {
        Self {
            snapshot: ArcSwap::from_pointee(snapshot),
            // Nobody is notified of the initial snapshot, so it must not count as unread.
            read: AtomicBool::new(true),
        }
    }

    pub(crate) fn read(&self) -> Arc<Snapshot> {
        let snapshot = self.snapshot.load_full();
        self.read.store(true, Ordering::Release);
        snapshot
    }
}

pub(crate) struct SimThread<F> {
    pub(crate) world: World,
    pub(crate) pacer: Pacer,
    pub(crate) commands: Receiver<Command>,
    pub(crate) published: Arc<Published>,
    pub(crate) on_publish: F,
}

impl<F: Fn()> SimThread<F> {
    /// Runs until every command sender is dropped.
    pub(crate) fn run(mut self) {
        loop {
            let received = match self.pacer.due() {
                None => self
                    .commands
                    .recv()
                    .map_err(|_| RecvTimeoutError::Disconnected),
                // Returns a waiting command even when the deadline has already passed.
                Some(due) => self.commands.recv_deadline(due),
            };
            match received {
                Ok(command) => self.apply(command),
                Err(RecvTimeoutError::Timeout) => self.tick(),
                Err(RecvTimeoutError::Disconnected) => return,
            }
            self.publish();
        }
    }

    fn apply(&mut self, command: Command) {
        let now = Instant::now();
        match command {
            Command::SetSpeed(speed) => self.pacer.set_speed(speed, now),
            Command::TogglePause => self.pacer.toggle_pause(now),
            Command::StepDay => {
                self.pacer.set_speed(TickSpeed::Pause, now);
                self.world.tick_day();
            }
        }
    }

    fn tick(&mut self) {
        let interrupt = self.world.tick_day();
        let now = Instant::now();
        if interrupt.is_some() && self.pacer.speed() == TickSpeed::RunToInterrupt {
            self.pacer.set_speed(TickSpeed::Pause, now);
        } else {
            self.pacer.ticked(now);
        }
    }

    /// At speeds that outrun the display, skip snapshots the UI would never show: publish only
    /// once the previous one was read. The next tick is imminent, so nothing stays stale.
    fn publish(&self) {
        let read = self.published.read.swap(false, Ordering::AcqRel);
        if read || !self.pacer.outruns_ui() {
            let snapshot = self.world.snapshot(self.pacer.speed());
            self.published.snapshot.store(Arc::new(snapshot));
            (self.on_publish)();
        }
    }
}
