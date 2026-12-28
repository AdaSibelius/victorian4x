//! Dedicated simulation thread runner and atomic snapshot channel.

mod pacing;
mod sim_thread;

use std::io;
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use crossbeam_channel::Sender;
use defs::{Command, Snapshot, TickSpeed};
use sim::World;

use pacing::Pacer;
use sim_thread::{Published, SimThread};

/// The simulation thread ended early, which only happens when it panicked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the simulation thread has stopped")]
pub struct SimStopped;

/// Handle to the simulation thread. Dropping it stops and joins the thread.
pub struct Runner {
    commands: Option<Sender<Command>>,
    published: Arc<Published>,
    thread: Option<JoinHandle<()>>,
}

impl Runner {
    /// Start simulating `world`, paused. `on_publish` runs on the simulation thread after each
    /// new snapshot; use it to wake the UI, and keep it short.
    pub fn spawn(world: World, on_publish: impl Fn() + Send + 'static) -> io::Result<Self> {
        let (sender, receiver) = crossbeam_channel::unbounded();
        let published = Arc::new(Published::new(world.snapshot(TickSpeed::Pause)));
        let sim_thread = SimThread {
            world,
            pacer: Pacer::paused(),
            commands: receiver,
            published: Arc::clone(&published),
            on_publish,
        };
        let thread = thread::Builder::new()
            .name("simulation".to_owned())
            .spawn(move || sim_thread.run())?;
        Ok(Self {
            commands: Some(sender),
            published,
            thread: Some(thread),
        })
    }

    /// Queue a command. Never blocks.
    pub fn send(&self, command: Command) -> Result<(), SimStopped> {
        let sender = self.commands.as_ref().ok_or(SimStopped)?;
        sender.send(command).map_err(|_| SimStopped)
    }

    /// The latest snapshot. Never blocks. Call once per UI frame: at speed 5 each call lets the
    /// simulation publish one more.
    pub fn snapshot(&self) -> Arc<Snapshot> {
        self.published.read()
    }

    /// Stop the thread and wait for it, reporting whether it had panicked.
    pub fn shutdown(mut self) -> Result<(), SimStopped> {
        self.stop()
    }

    fn stop(&mut self) -> Result<(), SimStopped> {
        self.commands = None;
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
