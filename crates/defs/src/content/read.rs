//! Reads the files of a definition directory.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use ron::extensions::Extensions;
use serde::de::DeserializeOwned;

use super::check::{Entry, Keyed};
use super::error::DefsError;
use crate::IdVec;

pub(super) fn read<T: DeserializeOwned>(dir: &Path, file: &str) -> Result<T, DefsError> {
    let path = dir.join(file);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(source) => return Err(DefsError::Read { path, source }),
    };
    parse(&text, path)
}

/// Read an optional file, or its built-in text when the directory has none.
pub(super) fn read_or<T: DeserializeOwned>(
    dir: &Path,
    file: &str,
    standard: &str,
) -> Result<T, DefsError> {
    match read(dir, file) {
        Err(DefsError::Read { path, source }) if source.kind() == ErrorKind::NotFound => {
            parse(standard, path)
        }
        other => other,
    }
}

pub(super) fn parse<T: DeserializeOwned>(text: &str, path: PathBuf) -> Result<T, DefsError> {
    // Lets files write `unlocked_by: "steam_power"` without `Some(...)`.
    ron::Options::default()
        .with_default_extension(Extensions::IMPLICIT_SOME)
        .from_str(text)
        .map_err(|source| DefsError::Parse {
            path,
            source: Box::new(source),
        })
}

/// Convert the entries of a keyed file in order, so positions become IDs.
pub(super) fn link<R: Keyed, T, I>(
    file: &'static str,
    raw: Vec<R>,
    convert: impl Fn(Entry, R) -> Result<T, DefsError>,
) -> Result<IdVec<I, T>, DefsError> {
    raw.into_iter()
        .map(|raw| {
            let entry = &raw.key().to_owned();
            convert(Entry { file, entry }, raw)
        })
        .collect()
}
