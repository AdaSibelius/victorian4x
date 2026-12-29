//! Starts the real binary and reads what it prints.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

pub fn temp_file(name: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(name)
}

/// `data` is relative to this crate.
pub fn cli(data: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cli"))
        .arg("--data")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join(data))
        .args(args)
        .output()
        .expect("the cli starts")
}

pub fn state_hash(output: &Output) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{output:?}");
    let line = stdout.lines().find_map(|l| l.strip_prefix("state hash: "));
    let hash = line.expect("the state hash is printed").to_owned();
    assert_eq!(hash.len(), 64, "{hash}");
    hash
}
