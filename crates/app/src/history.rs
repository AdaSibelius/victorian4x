//! The way back through everything the player looked at.

use crate::selection::Selection;

/// Maximum selection snapshots kept in navigation history (`⌘[` / `⌘]`).
const MAX_HISTORY: usize = 64;

/// Linear selection navigation history supporting `⌘[` (back) and `⌘]` (forward).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NavHistory {
    entries: Vec<Selection>,
    cursor: Option<usize>,
}

impl NavHistory {
    pub fn push(&mut self, selection: Selection) {
        if let Some(pos) = self.cursor {
            if self.entries.get(pos) == Some(&selection) {
                return;
            }
            self.entries.truncate(pos + 1);
        }
        self.entries.push(selection);
        if self.entries.len() > MAX_HISTORY {
            let overflow = self.entries.len() - MAX_HISTORY;
            self.entries.drain(0..overflow);
        }
        self.cursor = Some(self.entries.len() - 1);
    }

    pub fn can_back(&self) -> bool {
        self.cursor.is_some_and(|pos| pos > 0)
    }

    pub fn can_forward(&self) -> bool {
        self.cursor.is_some_and(|pos| pos + 1 < self.entries.len())
    }

    pub fn back(&mut self) -> Option<Selection> {
        let pos = self.cursor?.checked_sub(1)?;
        self.cursor = Some(pos);
        self.entries.get(pos).copied()
    }

    pub fn forward(&mut self) -> Option<Selection> {
        let pos = self.cursor? + 1;
        let entry = *self.entries.get(pos)?;
        self.cursor = Some(pos);
        Some(entry)
    }
}
