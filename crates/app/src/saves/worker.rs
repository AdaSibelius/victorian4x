//! The thread that reads and writes saves and opens campaigns, so that the window never waits. It
//! does one thing after the other: what was saved first is there for what is loaded next.

use std::io;
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use crossbeam_channel::{Receiver, Sender};
use sim::World;

use super::names::next_autosave;
use super::{Content, SaveEntry, SaveError, SaveFolder, Summary, Unreadable};
use crate::campaign::{Campaign, Setup};

/// Wakes the window.
pub type Wake = Arc<dyn Fn() + Send + Sync>;

pub enum Job {
    /// Look for files that came, went, or changed.
    List,
    Save {
        kind: Kind,
        /// From the simulation thread.
        bytes: Receiver<Vec<u8>>,
    },
    Load(String),
    Start(Setup),
}

/// Who asked for a save.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Player {
        name: String,
        replace: bool,
    },
    /// The game itself, for this campaign.
    Auto(Summary),
}

pub enum Event {
    /// Every file in the folder, newest first, or why there is no list.
    Listed(Result<Vec<SaveEntry>, String>),
    Saved(Kind, Result<(), SaveError>),
    Opened(Box<Campaign>),
    /// Why there is no campaign.
    NotOpened(String),
}

pub struct Worker {
    jobs: Option<Sender<Job>>,
    pub events: Receiver<Event>,
    thread: Option<JoinHandle<()>>,
}

impl Worker {
    pub fn spawn(folder: SaveFolder, wake: Wake) -> io::Result<Self> {
        let (jobs, to_do) = crossbeam_channel::unbounded();
        let (done, events) = crossbeam_channel::unbounded();
        let mut desk = Desk {
            folder,
            saves: Vec::new(),
            done,
            wake,
        };
        let thread = thread::Builder::new()
            .name("saves".to_owned())
            .spawn(move || desk.serve(&to_do))?;
        Ok(Self {
            jobs: Some(jobs),
            events,
            thread: Some(thread),
        })
    }

    pub fn send(&self, job: Job) {
        let jobs = self.jobs.as_ref().expect("it is there until the drop");
        jobs.send(job)
            .expect("the thread of saves never ends first");
    }
}

impl Drop for Worker {
    /// Waits for what is being saved.
    fn drop(&mut self) {
        self.jobs = None;
        if let Some(thread) = self.thread.take() {
            // A panic was already printed by the thread; dropping has no one to tell.
            let _ = thread.join();
        }
    }
}

struct Desk {
    folder: SaveFolder,
    saves: Vec<SaveEntry>,
    done: Sender<Event>,
    wake: Wake,
}

impl Desk {
    fn serve(&mut self, to_do: &Receiver<Job>) {
        loop {
            // Files are read for the list only while there is nothing else to do.
            let unread = self
                .saves
                .iter()
                .position(|it| it.content == Content::Unknown);
            let job = match unread {
                Some(_) => to_do.try_recv(),
                None => to_do.recv().map_err(Into::into),
            };
            match (job, unread) {
                (Ok(job), _) => self.work(job),
                (Err(crossbeam_channel::TryRecvError::Empty), Some(index)) => {
                    let content = match self.read(&self.saves[index].name) {
                        Ok(world) => {
                            Content::Campaign(Summary::of(world.defs(), world.state().date))
                        }
                        Err(reason) => Content::Unreadable(reason),
                    };
                    self.saves[index].content = content;
                    self.tell(Event::Listed(Ok(self.saves.clone())));
                }
                (Err(_), _) => return,
            }
        }
    }

    fn work(&mut self, job: Job) {
        match job {
            Job::List => self.list(),
            Job::Save { kind, bytes } => {
                let result = self.save(&kind, &bytes);
                self.tell(Event::Saved(kind, result));
                self.list();
            }
            Job::Load(name) => {
                let world = self.read(&name).map_err(|reason| {
                    let what = reason.in_a_sentence();
                    format!("“{name}” {what}. {}", reason.explanation())
                });
                let is_missing = world.is_err();
                self.open(world);
                if is_missing {
                    // The list knew nothing of it, for instance because the file is gone.
                    self.list();
                }
            }
            Job::Start(setup) => self.open(Ok(setup.world())),
        }
    }

    fn open(&self, world: Result<World, String>) {
        let wake = Arc::clone(&self.wake);
        let opened = world.and_then(|world| {
            Campaign::run(world, move || wake()).map_err(|error| format!("{error:#}"))
        });
        self.tell(match opened {
            Ok(campaign) => Event::Opened(Box::new(campaign)),
            Err(reason) => Event::NotOpened(reason),
        });
    }

    fn save(&self, kind: &Kind, bytes: &Receiver<Vec<u8>>) -> Result<(), SaveError> {
        let bytes = bytes.recv().map_err(|_| SaveError::SimStopped)?;
        match kind {
            Kind::Player { name, replace } => self.folder.write(name, &bytes, *replace),
            Kind::Auto(campaign) => {
                let name = next_autosave(campaign, &self.folder.entries()?);
                self.folder.write(&name, &bytes, true)
            }
        }
    }

    fn read(&self, name: &str) -> Result<World, Unreadable> {
        let bytes = self.folder.read(name);
        let bytes = bytes.map_err(|error| Unreadable::Disk(error.to_string()))?;
        Ok(World::load(&bytes)?)
    }

    /// What was read before stays known while the file is the same.
    fn list(&mut self) {
        let listed = self.folder.entries().map(|mut entries| {
            for entry in &mut entries {
                let known = self.saves.iter().find(|it| {
                    (&it.name, it.written, it.bytes) == (&entry.name, entry.written, entry.bytes)
                });
                if let Some(known) = known {
                    entry.content = known.content.clone();
                }
            }
            entries
        });
        self.saves = listed.as_ref().cloned().unwrap_or_default();
        let listed = listed.map_err(|error| super::disk_problem(&error));
        self.tell(Event::Listed(listed));
    }

    fn tell(&self, event: Event) {
        // Nobody listens any more once the window is closed.
        let _ = self.done.send(event);
        (self.wake)();
    }
}
