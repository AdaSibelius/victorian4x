//! The folder of saves. Every save is written in full next to its place and then moved there, so
//! a crash or a full disk never costs an earlier one.

use std::fs::{self, File};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::{env, process};

use anyhow::Context as _;

use super::{Content, SaveEntry, SaveError};

const EXTENSION: &str = "ironledger";

#[derive(Clone, Debug)]
pub struct SaveFolder(pub PathBuf);

impl SaveFolder {
    /// Where programs of this system keep what is theirs. It need not exist yet.
    pub fn of_this_user() -> anyhow::Result<Self> {
        let home = env::var_os("HOME").context("finding the folder of saves: HOME is not set")?;
        let data = if cfg!(target_os = "macos") {
            "Library/Application Support"
        } else {
            ".local/share"
        };
        let path = Path::new(&home).join(data).join("Iron Ledger/Saves");
        Ok(Self(path))
    }

    /// For the player, who knows their home as `~`.
    pub fn short_path(&self) -> PathBuf {
        let home = env::var_os("HOME");
        let below = home.and_then(|home| self.0.strip_prefix(home).ok());
        below.map_or_else(|| self.0.clone(), |below| Path::new("~").join(below))
    }

    /// Newest first, and not read yet.
    pub fn entries(&self) -> io::Result<Vec<SaveEntry>> {
        let files = match fs::read_dir(&self.0) {
            Ok(files) => files,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        let mut entries = Vec::new();
        for file in files {
            let path = file?.path();
            let is_save = path.extension().is_some_and(|it| it == EXTENSION);
            let name = path.file_stem().and_then(|name| name.to_str());
            let Some(name) = name.filter(|name| is_save && !name.starts_with('.')) else {
                continue;
            };
            let about = fs::metadata(&path)?;
            entries.push(SaveEntry {
                name: name.to_owned(),
                written: about.modified()?,
                bytes: about.len(),
                content: Content::Unknown,
            });
        }
        entries.sort_by(|a, b| (b.written, &a.name).cmp(&(a.written, &b.name)));
        Ok(entries)
    }

    pub fn read(&self, name: &str) -> io::Result<Vec<u8>> {
        fs::read(self.file(name))
    }

    /// Takes the place of an earlier save of that name only if `replace` says so.
    pub fn write(&self, name: &str, bytes: &[u8], replace: bool) -> Result<(), SaveError> {
        let path = self.file(name);
        if !replace && path.try_exists()? {
            return Err(SaveError::Exists);
        }
        fs::create_dir_all(&self.0)?;
        // Two games may run at once.
        let unfinished = self.0.join(format!(".unfinished-{}", process::id()));
        let written = write_through(&unfinished, bytes).and_then(|()| {
            // Replaces the earlier file in one step.
            fs::rename(&unfinished, &path)
        });
        if written.is_err() {
            // It may never have come to be. Why the save failed matters more than this file.
            let _ = fs::remove_file(&unfinished);
        }
        Ok(written?)
    }

    fn file(&self, name: &str) -> PathBuf {
        self.0.join(format!("{name}.{EXTENSION}"))
    }
}

/// Returns once the bytes are on the disk and not only on their way.
fn write_through(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}
