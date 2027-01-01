//! Dedicated simulation thread runner and atomic snapshot channel.

mod companies;
mod figures;
mod figures_budget;
mod figures_companies;
mod figures_crises;
mod figures_diplomacy;
mod figures_forces;
mod measures;
mod pacing;
mod parallel;
mod projector;
mod sim_thread;
mod standing;

use std::io;
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use crossbeam_channel::{Receiver, Sender};
use defs::{Command, Snapshot, TickSpeed};
use sim::World;

pub use projector::Projector;

use pacing::Pacer;
use sim_thread::{Message, Published, SimThread};

/// The simulation thread ended early, which only happens when it panicked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the simulation thread has stopped")]
pub struct SimStopped;

/// Handle to the simulation thread. Dropping it stops and joins the thread.
pub struct Runner {
    messages: Option<Sender<Message>>,
    published: Arc<Published>,
    thread: Option<JoinHandle<()>>,
}

impl Runner {
    /// Start simulating `world`, paused. `on_publish` runs on the simulation thread after each
    /// new snapshot, and once more if the thread crashes; use it to wake the UI, and keep it
    /// short.
    pub fn spawn(world: World, on_publish: impl Fn() + Send + 'static) -> io::Result<Self> {
        let (sender, receiver) = crossbeam_channel::unbounded();
        let projector = Projector::default();
        let first = projector.snapshot(&world, TickSpeed::Pause, None);
        let published = Arc::new(Published::new(first));
        let sim_thread = SimThread {
            world,
            projector,
            refusal: None,
            pacer: Pacer::paused(),
            messages: receiver,
            published: Arc::clone(&published),
            on_publish,
        };
        let thread = thread::Builder::new()
            .name("simulation".to_owned())
            .spawn(move || sim_thread.run())?;
        Ok(Self {
            messages: Some(sender),
            published,
            thread: Some(thread),
        })
    }

    /// Queue a command. Never blocks.
    pub fn send(&self, command: Command) -> Result<(), SimStopped> {
        self.tell(Message::Command(command))
    }

    /// Ask for a save of the world after all commands sent so far. Never blocks: the bytes arrive
    /// once the day that is being simulated is over, and the receiver fails if the thread stops
    /// before. The simulation goes on at its speed.
    pub fn save(&self) -> Result<Receiver<Vec<u8>>, SimStopped> {
        let (reply, bytes) = crossbeam_channel::bounded(1);
        self.tell(Message::Save(reply))?;
        Ok(bytes)
    }

    fn tell(&self, message: Message) -> Result<(), SimStopped> {
        let sender = self.messages.as_ref().ok_or(SimStopped)?;
        sender.send(message).map_err(|_| SimStopped)
    }

    /// The latest snapshot. Never blocks. Call once per UI frame: at speed 5 each call lets the
    /// simulation publish one more.
    pub fn snapshot(&self) -> Arc<Snapshot> {
        self.published.read()
    }

    /// Whether the simulation thread has crashed. The latest snapshot stays readable, but no newer
    /// one will come.
    pub fn has_crashed(&self) -> bool {
        self.published.has_crashed()
    }

    /// Stop the thread and wait for it, reporting whether it had panicked.
    pub fn shutdown(mut self) -> Result<(), SimStopped> {
        self.stop()
    }

    fn stop(&mut self) -> Result<(), SimStopped> {
        self.messages = None;
        match self.thread.take() {
            Some(thread) => thread.join().map_err(|_| SimStopped),
            None => Ok(()),
        }
    }
}

impl Drop for Runner {
    fn drop(&mut self) {
        // A panic was already printed by the simulation thread; dropping has no one to tell.
        let _ = self.stop();
    }
}
