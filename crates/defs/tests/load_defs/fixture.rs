//! The valid fixture directory, and copies of it with one thing broken.

use std::fs;
use std::path::{Path, PathBuf};

use defs::{load_defs, Defs, DefsError};

const FILES: [&str; 15] = [
    "goods.ron",
    "buildings.ron",
    "methods.ron",
    "techs.ron",
    "components.ron",
    "link_modes.ron",
    "professions.ron",
    "interest_groups.ron",
    "scenario.ron",
    "economy.ron",
    "governance.ron",
    "military.ron",
    "livelihoods.ron",
    "budget.ron",
    "companies.ron",
];

pub fn valid_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/valid")
}

/// A copy of the valid fixture. Each test uses its own `name`, since tests run in parallel.
pub fn copy_of_valid(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(&dir).expect("test directory is writable");
    for file in FILES {
        let text = fs::read_to_string(valid_dir().join(file)).expect("fixture is readable");
        fs::write(dir.join(file), text).expect("test directory is writable");
    }
    dir
}

/// Load the valid fixture after replacing the first `from` in `file` with `to`.
pub fn load_with(name: &str, file: &str, from: &str, to: &str) -> Result<Defs, DefsError> {
    let dir = copy_of_valid(name);
    let path = dir.join(file);
    let text = fs::read_to_string(&path).expect("copied fixture is readable");
    assert!(text.contains(from), "{name}: `{from}` is not in {file}");
    fs::write(&path, text.replacen(from, to, 1)).expect("test directory is writable");
    load_defs(&dir)
}
