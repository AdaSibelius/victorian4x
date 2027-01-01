//! Pictures of the start screen and of saving and loading. On none of them a text covers another
//! that belongs to the same screen or dialog, or is cut off.

use std::path::PathBuf;
use std::time::Instant;

use super::super::files::desk;
use super::super::layout::assert_apart;
use super::*;
use crate::files::{Dialog, FileDesk, LoadDialog, Notice, SaveDialog, SaveState};
use crate::maps::Map;
use crate::saves::tests::SMALL;
use crate::start::StartScreen;
use crate::ui::show_start;

/// A picture, and the first text of what it is about. All later texts lie on top of the map.
struct Shot {
    name: &'static str,
    first: &'static str,
    click: Option<&'static str>,
    desk: FileDesk,
}

fn shots() -> [Shot; 6] {
    let shot = |name, first| Shot {
        name,
        first,
        click: None,
        desk: desk(),
    };
    let save = |name: &'static str, state| Shot {
        desk: FileDesk {
            dialog: Some(Dialog::Save(SaveDialog { name: None, state })),
            ..desk()
        },
        ..shot(name, "Save campaign")
    };
    let taken = "Before the Oregon crisis".to_owned();
    let mut replace = save("replace", SaveState::Confirming(taken.clone()));
    if let Some(Dialog::Save(dialog)) = &mut replace.desk.dialog {
        dialog.name = Some(taken);
    }
    let problem = "Not saved: no permission for the folder of saves. No earlier save was changed.";
    let since = Instant::now();
    let mut menu = shot("menu", "Save…");
    menu.click = Some("Game");
    menu.desk.last_autosave = Some(since);
    menu.desk.notice = Some(Notice::Saved {
        name: "Britain 15 Jan 1836".to_owned(),
        since,
    });
    let mut load = shot("load", "Load campaign");
    load.desk.dialog = Some(Dialog::Load(LoadDialog {
        chosen: Some("Britain 1 Jan 1837".to_owned()),
        problem: None,
    }));
    let mut autosave = shot(
        "autosave-failed",
        "Autosave failed: the disk is full. You are still in your campaign.",
    );
    autosave.desk.notice = Some(Notice::AutosaveFailed {
        reason: "the disk is full".to_owned(),
        was_leaving: true,
    });
    [
        menu,
        save("save", SaveState::Asking),
        replace,
        save("save-failed", SaveState::Failed(problem.to_owned())),
        load,
        autosave,
    ]
}

fn check(drawn: &Drawn, first: &str, name: &str) {
    let start = drawn.texts.iter().position(|it| it.text == first);
    let start = start.unwrap_or_else(|| panic!("{name}: {first:?} is shown"));
    let texts = drawn.texts[start..].iter();
    let texts: Vec<_> = texts.filter(|it| !it.text.trim().is_empty()).collect();
    assert_apart(&texts, name);
    for text in texts {
        assert!(!text.is_cut_off && !text.is_shortened, "{name}: {text:?}");
    }
}

#[test]
#[ignore = "writes files: the stage `app-ignored` of the full gate runs it, and whoever needs them"]
fn capture_start_and_saves_in_the_usual_window() {
    capture(USUAL);
}

#[test]
#[ignore = "writes files: the stage `app-ignored` of the full gate runs it, and whoever needs them"]
fn capture_start_and_saves_in_the_smallest_window() {
    capture(MIN_WINDOW_SIZE);
}

fn capture(size: Vec2) {
    let folder = captures();
    let mut start = StartScreen::new(vec![
        (Map::Earth, (**EARTH_1836).clone()),
        (Map::NorthAtlantic, (**SMALL).clone()),
    ]);
    start.seed = "730114".to_owned();
    let mut saves = desk();
    let (drawn, shown) = picture(size, None, |ctx| show_start(ctx, &mut start, &mut saves));
    check(&drawn, "Iron Ledger", &format!("start at {size}"));
    write(&folder, "start", size, &shown);

    let mut empty = FileDesk {
        folder: PathBuf::from("~"),
        ..FileDesk::default()
    };
    start.seed = "a seed".to_owned();
    start.find = "atlantis".to_owned();
    let (drawn, shown) = picture(size, None, |ctx| show_start(ctx, &mut start, &mut empty));
    check(&drawn, "Iron Ledger", &format!("start-empty at {size}"));
    write(&folder, "start-empty", size, &shown);

    let world = World::new(Arc::clone(&EARTH_1836), 42);
    let snapshot = Projector::default().snapshot(&world, TickSpeed::Pause, None);
    let facts = Facts {
        defs: &EARTH_1836,
        snapshot: &snapshot,
    };
    for shot in shots() {
        let mut shell = ShellState {
            files: shot.desk,
            ..ShellState::default()
        };
        let (drawn, shown) = picture(size, shot.click, |ctx| {
            show(ctx, &mut shell, facts);
        });
        check(&drawn, shot.first, &format!("{} at {size}", shot.name));
        write(&folder, shot.name, size, &shown);
    }
}
