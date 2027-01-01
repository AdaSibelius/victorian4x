//! Which campaign runs, and when it is saved. Does what the player asks for in [`FileDesk`].

use std::io;
use std::time::{Duration, Instant};

use crate::campaign::Campaign;
use crate::files::{Dialog, FileDesk, Notice, Request, SaveState};
use crate::saves::{Event, Job, Kind, SaveError, SaveFolder, Summary, Wake, Worker};

/// A month takes only seconds at full speed, and a save of the Earth has 42 MB. So the clock on
/// the wall decides and not the date in the game.
pub const AUTOSAVE_EVERY: Duration = Duration::from_secs(5 * 60);

pub struct Session {
    pub campaign: Option<Campaign>,
    folder: SaveFolder,
    worker: Worker,
    /// Where to go once the autosave is written.
    departure: Option<Departure>,
    /// The latest one that a failed autosave stood in the way of.
    refused: Option<Departure>,
    /// Saves that the disk has not confirmed or refused yet.
    unanswered: usize,
    /// When the game last tried to save by itself, or the campaign began.
    last_try: Instant,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Departure {
    Load(String),
    StartScreen,
}

impl Session {
    pub fn new(folder: SaveFolder, campaign: Option<Campaign>, wake: Wake) -> io::Result<Self> {
        let worker = Worker::spawn(folder.clone(), wake)?;
        worker.send(Job::List);
        Ok(Self {
            campaign,
            folder,
            worker,
            departure: None,
            refused: None,
            unanswered: 0,
            last_try: Instant::now(),
        })
    }

    /// Call once per frame. Returns whether another campaign runs now, or none: the window then
    /// forgets what was open and selected.
    pub fn update(&mut self, desk: &mut FileDesk, now: Instant) -> bool {
        let mut is_other = false;
        for request in std::mem::take(&mut desk.requests) {
            is_other |= self.grant(request, desk);
        }
        while let Ok(event) = self.worker.events.try_recv() {
            is_other |= self.hear(event, desk, now);
        }
        if self.departure.is_none() && self.next_autosave().is_some_and(|due| due <= now) {
            self.autosave(now);
        }
        is_other
    }

    /// When the game will save by itself, if the campaign has changed.
    pub fn next_autosave(&self) -> Option<Instant> {
        let campaign = self.campaign.as_ref()?;
        campaign
            .needs_saving()
            .then_some(self.last_try + AUTOSAVE_EVERY)
    }

    /// Save what would be lost, and wait for the disk. Returns why that failed.
    pub fn close(&mut self) -> Result<(), SaveError> {
        // If this fails, the campaign counts as unsaved again, and the autosave below follows.
        let _ = self.finish_saving();
        let needs_saving = self.campaign.as_mut().is_some_and(|campaign| {
            // A day may have passed since the last frame.
            campaign.snapshot();
            campaign.needs_saving()
        });
        if needs_saving {
            self.autosave(Instant::now());
        }
        self.finish_saving()
    }

    /// Wait until nothing is on its way to the disk. Returns what became of the last save.
    fn finish_saving(&mut self) -> Result<(), SaveError> {
        let mut last = Ok(());
        while self.unanswered > 0 {
            let event = self.worker.events.recv();
            if let Event::Saved(_, result) = event.map_err(|_| SaveError::SimStopped)? {
                self.answered(&result);
                last = result;
            }
        }
        last
    }

    fn answered(&mut self, result: &Result<(), SaveError>) {
        self.unanswered -= 1;
        if let (Err(_), Some(campaign)) = (result, &mut self.campaign) {
            campaign.not_saved();
        }
    }

    fn grant(&mut self, request: Request, desk: &mut FileDesk) -> bool {
        match request {
            Request::List => self.worker.send(Job::List),
            Request::Save { name, replace } => self.save(Kind::Player { name, replace }),
            Request::Load(name) => {
                desk.opening = Some(format!("Loading “{name}”…"));
                return self.leave(Departure::Load(name), desk);
            }
            Request::Start(setup) => {
                desk.opening = Some("Starting the campaign…".to_owned());
                self.worker.send(Job::Start(setup));
            }
            Request::ToStartScreen => {
                desk.opening = Some("Saving the campaign…".to_owned());
                return self.leave(Departure::StartScreen, desk);
            }
            Request::LeaveUnsaved => {
                desk.notice = None;
                if let Some(departure) = self.refused.take() {
                    return self.depart(departure, desk);
                }
            }
            Request::ShowFolder => {
                if let Err(error) = show_folder(&self.folder) {
                    let text = format!("The folder of saves was not opened: {error}");
                    desk.notice = Some(Notice::Other(text));
                }
            }
        }
        false
    }

    /// Save the campaign first, if it would lose something.
    fn leave(&mut self, departure: Departure, desk: &mut FileDesk) -> bool {
        // A save that is still on its way may fail, and by then the campaign would be gone.
        let is_unsaved = self.campaign.as_ref().is_some_and(Campaign::needs_saving);
        if is_unsaved || self.unanswered > 0 {
            self.departure = Some(departure);
            self.autosave(Instant::now());
            return false;
        }
        self.depart(departure, desk)
    }

    fn depart(&mut self, departure: Departure, desk: &mut FileDesk) -> bool {
        match departure {
            Departure::Load(name) => {
                desk.opening = Some(format!("Loading “{name}”…"));
                self.worker.send(Job::Load(name));
                false
            }
            Departure::StartScreen => {
                desk.opening = None;
                self.campaign = None;
                true
            }
        }
    }

    fn autosave(&mut self, now: Instant) {
        self.last_try = now;
        if let Some(campaign) = &mut self.campaign {
            let date = campaign.snapshot().date;
            let summary = Summary::of(&campaign.defs, date);
            self.save(Kind::Auto(summary));
        }
    }

    fn save(&mut self, kind: Kind) {
        let Some(campaign) = &mut self.campaign else {
            return;
        };
        // A stopped simulation drops the sender of the bytes, which the worker then reports.
        let bytes = campaign
            .save()
            .unwrap_or_else(|_| crossbeam_channel::bounded(0).1);
        self.unanswered += 1;
        self.worker.send(Job::Save { kind, bytes });
    }

    fn hear(&mut self, event: Event, desk: &mut FileDesk, now: Instant) -> bool {
        match event {
            Event::Listed(Ok(saves)) => {
                desk.saves = saves;
                desk.list_problem = None;
            }
            Event::Listed(Err(reason)) => {
                desk.saves.clear();
                desk.list_problem = Some(reason);
            }
            Event::Saved(kind, result) => {
                self.answered(&result);
                return match kind {
                    Kind::Player { name, .. } => {
                        saved_by_player(name, result, desk, now);
                        false
                    }
                    Kind::Auto(_) => self.autosaved(result, desk, now),
                };
            }
            Event::Opened(campaign) => {
                self.campaign = Some(*campaign);
                self.last_try = now;
                *desk = FileDesk {
                    saves: std::mem::take(&mut desk.saves),
                    list_problem: desk.list_problem.take(),
                    folder: std::mem::take(&mut desk.folder),
                    ..FileDesk::default()
                };
                return true;
            }
            Event::NotOpened(reason) => {
                desk.opening = None;
                match &mut desk.dialog {
                    Some(Dialog::Load(dialog)) => dialog.problem = Some(reason),
                    _ => desk.notice = Some(Notice::Other(reason)),
                }
            }
        }
        false
    }

    fn autosaved(
        &mut self,
        result: Result<(), SaveError>,
        desk: &mut FileDesk,
        now: Instant,
    ) -> bool {
        match (result, self.departure.take()) {
            (Ok(()), departure) => {
                desk.last_autosave = Some(now);
                if matches!(desk.notice, Some(Notice::AutosaveFailed { .. })) {
                    desk.notice = None;
                }
                departure.is_some_and(|departure| self.depart(departure, desk))
            }
            (Err(error), departure) => {
                let was_leaving = departure.is_some();
                if was_leaving {
                    // The notice has the button to go there all the same.
                    (desk.dialog, desk.opening) = (None, None);
                }
                self.refused = departure;
                desk.notice = Some(Notice::AutosaveFailed {
                    reason: error.to_string(),
                    was_leaving,
                });
                false
            }
        }
    }
}

fn saved_by_player(name: String, result: Result<(), SaveError>, desk: &mut FileDesk, now: Instant) {
    let state = match result {
        Ok(()) => {
            if matches!(desk.dialog, Some(Dialog::Save(_))) {
                desk.dialog = None;
            }
            desk.notice = Some(Notice::Saved { name, since: now });
            return;
        }
        Err(SaveError::Exists) => SaveState::Confirming(name),
        Err(error) => {
            SaveState::Failed(format!("Not saved: {error}. No earlier save was changed."))
        }
    };
    if let Some(Dialog::Save(dialog)) = &mut desk.dialog {
        dialog.state = state;
    }
}

fn show_folder(folder: &SaveFolder) -> io::Result<()> {
    std::fs::create_dir_all(&folder.0)?;
    let program = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let mut started = std::process::Command::new(program).arg(&folder.0).spawn()?;
    // Ends as soon as the folder is open. Waiting for it here would stop the window.
    std::thread::spawn(move || started.wait());
    Ok(())
}

#[cfg(test)]
mod tests;
