//! Files in a folder of their own.

use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};
use std::{env, fs, process};

use defs::Defs;
use sim::World;

use super::*;

pub static SMALL: LazyLock<Arc<Defs>> = LazyLock::new(|| {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/north_atlantic");
    Arc::new(defs::load_defs(&data).expect("the shipped data is valid"))
});

/// A folder that does not exist yet and is gone after the test.
pub struct TestFolder(pub PathBuf);

impl TestFolder {
    pub fn new(test: &str) -> Self {
        let path = env::temp_dir().join(format!("iron-ledger-{test}-{}", process::id()));
        // Left over if an earlier process with this number was killed.
        let _ = fs::remove_dir_all(&path);
        Self(path)
    }

    pub fn saves(&self) -> SaveFolder {
        SaveFolder(self.0.join("Saves"))
    }

    pub fn file(&self, name: &str) -> PathBuf {
        self.0.join("Saves").join(format!("{name}.ironledger"))
    }
}

impl Drop for TestFolder {
    fn drop(&mut self) {
        // It may never have come to be.
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn first_day() -> Vec<u8> {
    World::new(Arc::clone(&SMALL), 42).save()
}

/// Every save with a byte changed, cut short at any length, or with a version 0 is damaged.
#[test]
fn each_way_to_spoil_a_save_has_its_own_reason() {
    let good = first_day();
    let why = |bytes: &[u8]| Unreadable::from(World::load(bytes).expect_err("it is spoiled"));
    let mut changed = good.clone();
    *changed.last_mut().expect("it is not empty") ^= 1;
    assert_eq!(why(&changed), Unreadable::Damaged);
    for length in [4, 6, 30, good.len() / 2, good.len() - 1] {
        assert_eq!(why(&good[..length]), Unreadable::Damaged, "{length} bytes");
    }
    // The version stands after the four letters of the kind.
    let with_version = |version: u32| {
        let mut bytes = good.clone();
        bytes[4..8].copy_from_slice(&version.to_le_bytes());
        bytes
    };
    let newest = u32::from_le_bytes(good[4..8].try_into().expect("four bytes"));
    let found = newest + 1;
    assert_eq!(
        why(&with_version(found)),
        Unreadable::Newer { found, newest }
    );
    assert_eq!(why(&with_version(0)), Unreadable::Damaged);
    assert_eq!(why(b"a photo"), Unreadable::NoSave);
    assert_eq!(why(b""), Unreadable::NoSave);
}

#[test]
fn an_earlier_save_is_replaced_only_on_request_and_never_by_half() {
    let folder = TestFolder::new("replace");
    let saves = folder.saves();
    saves.write("Mine", b"first", false).expect("it is written");
    let refused = saves.write("Mine", b"second", false);
    assert!(matches!(refused, Err(SaveError::Exists)));
    assert_eq!(saves.read("Mine").expect("it is there"), b"first");
    saves.write("Mine", b"second", true).expect("it is written");
    assert_eq!(saves.read("Mine").expect("it is there"), b"second");

    // Nothing can be created at the place of the unfinished file, so the disk refuses the bytes.
    let unfinished = format!(".unfinished-{}", process::id());
    let in_the_way = saves.0.join(unfinished);
    fs::create_dir_all(in_the_way.join("full")).expect("the folder is writable");
    let failed = saves.write("Mine", b"third", true);
    assert!(matches!(failed, Err(SaveError::Disk(_))));
    assert_eq!(saves.read("Mine").expect("it is there"), b"second");
    fs::remove_dir_all(in_the_way).expect("it was just created");

    // Neither half a file nor anything that is no save is listed.
    fs::write(saves.0.join("notes.txt"), "x").expect("the folder is writable");
    fs::write(saves.0.join(".hidden.ironledger"), "x").expect("the folder is writable");
    let names = saves.entries().expect("the folder is there");
    let names: Vec<_> = names.into_iter().map(|save| save.name).collect();
    assert_eq!(names, ["Mine"]);
}

#[test]
fn a_problem_of_the_disk_is_told_in_plain_words() {
    let told = |kind: io::ErrorKind| SaveError::from(io::Error::from(kind)).to_string();
    assert_eq!(told(io::ErrorKind::StorageFull), "the disk is full");
    let refused = told(io::ErrorKind::PermissionDenied);
    assert_eq!(refused, "no permission for the folder of saves");
}
