//! The loop that owns the world: apply commands, tick when due, publish.

use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

use arc_swap::ArcSwap;
use crossbeam_channel::{Receiver, RecvTimeoutError, Sender};
use defs::{Command, Interrupt, Snapshot, TickSpeed};
use sim::World;

use crate::pacing::Pacer;
use crate::projector::Projector;

/// The latest snapshot, plus whether the UI has read it. An unread snapshot always has an
/// `on_publish` call behind it; otherwise a fast run could wait for a UI that was never woken.
pub(crate) struct Published {
    snapshot: ArcSwap<Snapshot>,
    read: AtomicBool,
    crashed: AtomicBool,
}

impl Published {
    pub(crate) fn new(snapshot: Snapshot) -> Self {
        Self {
            snapshot: ArcSwap::from_pointee(snapshot),
            // Nobody is notified of the initial snapshot, so it must not count as unread.
            read: AtomicBool::new(true),
            crashed: AtomicBool::new(false),
        }
    }

    pub(crate) fn read(&self) -> Arc<Snapshot> {
        let snapshot = self.snapshot.load_full();
        self.read.store(true, Ordering::Release);
        snapshot
    }

    pub(crate) fn has_crashed(&self) -> bool {
        self.crashed.load(Ordering::Acquire)
    }
}

/// What the handle asks of the thread.
pub(crate) enum Message {
    Command(Command),
    /// Answer with the bytes of a save.
    Save(Sender<Vec<u8>>),
}

pub(crate) struct SimThread<F> {
    pub(crate) world: World,
    pub(crate) projector: Projector,
    /// Why the latest world command was refused.
    pub(crate) refusal: Option<String>,
    pub(crate) pacer: Pacer,
    pub(crate) messages: Receiver<Message>,
    pub(crate) published: Arc<Published>,
    pub(crate) on_publish: F,
}

impl<F: Fn()> SimThread<F> {
    /// Runs until every sender of messages is dropped. A crash is reported to the UI before the
    /// thread ends, since no snapshot would wake it any more.
    pub(crate) fn run(mut self) {
        // The world is never used again after a panic, so it may be left half changed.
        let result = catch_unwind(AssertUnwindSafe(|| self.serve()));
        if let Err(panic) = result {
            self.published.crashed.store(true, Ordering::Release);
            (self.on_publish)();
            resume_unwind(panic);
        }
    }

    fn serve(&mut self) {
        loop {
            let received = match self.pacer.due() {
                None => self
                    .messages
                    .recv()
                    .map_err(|_| RecvTimeoutError::Disconnected),
                // Returns a waiting message even when the deadline has already passed.
                Some(due) => self.messages.recv_deadline(due),
            };
            match received {
                Ok(Message::Command(command)) => self.apply(command),
                Ok(Message::Save(reply)) => {
                    // Whoever asked may have given up. Nothing changed, so nothing is published.
                    let _ = reply.send(self.world.save());
                    continue;
                }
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
                self.advance();
            }
            Command::World(command) => {
                let result = self.world.submit(command);
                self.refusal = result.err().map(|rejection| rejection.to_string());
            }
        }
    }

    fn tick(&mut self) {
        let interrupt = self.advance();
        let now = Instant::now();
        let to_interrupt = self.pacer.speed() == TickSpeed::RunToInterrupt;
        if interrupt.is_some_and(|event| to_interrupt || event.is_urgent()) {
            self.pacer.set_speed(TickSpeed::Pause, now);
        } else {
            self.pacer.ticked(now);
        }
    }

    fn advance(&mut self) -> Option<Interrupt> {
        let interrupt = self.world.tick_day();
        self.projector.day_passed(&self.world);
        interrupt
    }

    /// At speeds that outrun the display, skip snapshots the UI would never show: publish only
    /// once the previous one was read. The next tick is imminent, so nothing stays stale.
    fn publish(&self) {
        let read = self.published.read.swap(false, Ordering::AcqRel);
        if read || !self.pacer.outruns_ui() {
            let (speed, refusal) = (self.pacer.speed(), self.refusal.clone());
            let snapshot = self.projector.snapshot(&self.world, speed, refusal);
            self.published.snapshot.store(Arc::new(snapshot));
            (self.on_publish)();
        }
    }
}
