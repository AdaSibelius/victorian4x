//! What the player sees of saving and loading: the list of saves, an open dialog, and notices.
//! Panels write down what they want done as a [`Request`]; [`crate::session`] does it.

use std::path::PathBuf;
use std::time::Instant;

use defs::{Command, TickSpeed};

use crate::campaign::Setup;
use crate::saves::{Content, SaveEntry, Summary};

#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    /// Look at the folder again, where files come and go without the game.
    List,
    Save {
        name: String,
        replace: bool,
    },
    Load(String),
    Start(Setup),
    ToStartScreen,
    /// Go where the failed autosave stood in the way, without saving.
    LeaveUnsaved,
    ShowFolder,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Dialog {
    Save(SaveDialog),
    Load(LoadDialog),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SaveDialog {
    /// `None` until the dialog has suggested one.
    pub name: Option<String>,
    pub state: SaveState,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum SaveState {
    #[default]
    Asking,
    Saving,
    /// This name is taken.
    Confirming(String),
    Failed(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LoadDialog {
    /// By its name.
    pub chosen: Option<String>,
    pub problem: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Notice {
    Saved {
        name: String,
        since: Instant,
    },
    AutosaveFailed {
        reason: String,
        /// The player was about to load another campaign or go to the start screen.
        was_leaving: bool,
    },
    Other(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileDesk {
    /// Newest first.
    pub saves: Vec<SaveEntry>,
    /// Why there is no list.
    pub list_problem: Option<String>,
    pub folder: PathBuf,
    pub dialog: Option<Dialog>,
    pub notice: Option<Notice>,
    /// What is being opened. The window waits for it.
    pub opening: Option<String>,
    pub last_autosave: Option<Instant>,
    pub requests: Vec<Request>,
}

impl FileDesk {
    /// Open a dialog, for which the game pauses.
    pub fn open(&mut self, dialog: Dialog, commands: &mut Vec<Command>) {
        self.show(dialog);
        commands.push(Command::SetSpeed(TickSpeed::Pause));
    }

    /// The same where no campaign runs.
    pub fn show(&mut self, dialog: Dialog) {
        self.dialog = Some(dialog);
        self.request(Request::List);
    }

    /// Whether something covers the screens, so that keys must not reach them.
    pub fn covers_screens(&self) -> bool {
        self.dialog.is_some() || self.opening.is_some()
    }

    pub fn find(&self, name: &str) -> Option<&SaveEntry> {
        self.saves.iter().find(|save| save.name == name)
    }

    /// The newest save that can be loaded. `None` while it is not known which one that is.
    pub fn newest(&self) -> Option<(&SaveEntry, &Summary)> {
        let mut saves = self.saves.iter();
        let first = saves.find(|save| !matches!(save.content, Content::Unreadable(_)))?;
        match &first.content {
            Content::Campaign(summary) => Some((first, summary)),
            Content::Unknown | Content::Unreadable(_) => None,
        }
    }

    pub fn request(&mut self, request: Request) {
        self.requests.push(request);
    }
}
