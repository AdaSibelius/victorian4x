//! The Game menu, the dialogs of saves, and notices.

use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};

use defs::{Command, Date, TickSpeed};
use egui::{Event, Key, Modifiers};

use super::{Window, CAMPAIGN};
use crate::files::{Dialog, FileDesk, LoadDialog, Notice, Request, SaveDialog, SaveState};
use crate::maps::Map;
use crate::saves::{Content, SaveEntry, Summary, Unreadable};
use crate::shell::ShellState;

fn on(year: i32, month: u8, day: u8) -> Date {
    Date::new(year, month, day).expect("there is such a day")
}

/// A folder in which one of each kind of trouble has happened.
pub fn desk() -> FileDesk {
    let minute = Duration::from_secs(60);
    let save = |name: &str, minutes: u32, bytes, content| SaveEntry {
        name: name.to_owned(),
        written: SystemTime::now() - minute * minutes,
        bytes,
        content,
    };
    let campaign = |country: &str, map, date| {
        let country = country.to_owned();
        Content::Campaign(Summary { country, map, date })
    };
    let britain = |date| campaign("Britain", Map::Earth, date);
    let newer = Unreadable::Newer {
        found: 17,
        newest: 16,
    };
    let day = 24 * 60;
    FileDesk {
        folder: PathBuf::from("~/Library/Application Support/Iron Ledger/Saves"),
        saves: vec![
            save(
                "Autosave Britain 1",
                4,
                42_200_000,
                britain(on(1838, 4, 12)),
            ),
            save("Autosave Britain 3", 9, 42_100_000, britain(on(1838, 2, 3))),
            save(
                "Autosave Britain 2",
                14,
                42_000_000,
                britain(on(1837, 12, 19)),
            ),
            save(
                "Before the Oregon crisis",
                day,
                42_300_000,
                britain(on(1845, 11, 2)),
            ),
            save(
                "Prussia 3 Sep 1841",
                3 * day,
                90_000,
                campaign("Prussia", Map::NorthAtlantic, on(1841, 9, 3)),
            ),
            save(
                "Britain 1 Jan 1837",
                4 * day,
                19_000_000,
                Content::Unreadable(Unreadable::Damaged),
            ),
            save(
                "From another Mac",
                9 * day,
                43_000_000,
                Content::Unreadable(newer),
            ),
            save("Just copied", 11 * day, 42_000_000, Content::Unknown),
        ],
        ..FileDesk::default()
    }
}

fn window(files: FileDesk) -> Window {
    let shell = ShellState {
        files,
        ..ShellState::default()
    };
    Window::new(CAMPAIGN.clone(), shell)
}

fn press(window: &mut Window, key: Key, modifiers: Modifiers) -> Vec<Command> {
    let event = Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    };
    window.frame(vec![event]).commands
}

/// What a Mac sends for ⌘: both fields, unlike other systems.
const MAC_COMMAND: Modifiers = Modifiers {
    mac_cmd: true,
    ..Modifiers::COMMAND
};

const PAUSE: [Command; 1] = [Command::SetSpeed(TickSpeed::Pause)];

#[test]
fn command_keys_work_with_what_a_mac_sends() {
    for command in [Modifiers::COMMAND, MAC_COMMAND] {
        let mut game = window(desk());
        assert_eq!(press(&mut game, Key::S, command), PAUSE);
        assert!(matches!(game.shell.files.dialog, Some(Dialog::Save(_))));
        let mut game = window(desk());
        assert_eq!(press(&mut game, Key::O, command), PAUSE);
        assert!(matches!(game.shell.files.dialog, Some(Dialog::Load(_))));
        let mut game = window(desk());
        press(&mut game, Key::K, command);
        assert!(game.shell.palette_open);
    }
}

#[test]
fn keys_do_not_reach_the_game_behind_a_dialog() {
    let mut files = desk();
    files.dialog = Some(Dialog::Load(LoadDialog::default()));
    let mut game = window(files);
    game.settled();
    for key in [Key::Space, Key::Num5, Key::F3] {
        assert_eq!(press(&mut game, key, Modifiers::NONE), [], "{key:?}");
    }
    assert_eq!(game.shell.docked, None);
    press(&mut game, Key::Escape, Modifiers::NONE);
    assert_eq!(game.shell.files.dialog, None);
}

#[test]
fn the_game_menu_opens_both_dialogs_and_leaves_the_campaign() {
    for (item, is_open) in [
        (
            "Save…",
            (|it| matches!(it, Some(Dialog::Save(_)))) as fn(&_) -> bool,
        ),
        ("Load…", |it| matches!(it, Some(Dialog::Load(_)))),
    ] {
        let mut game = window(desk());
        game.click("Game");
        assert_eq!(game.click(item), PAUSE);
        assert!(is_open(&game.shell.files.dialog), "{item}");
    }
    for (item, request) in [
        ("Back to the start screen", Request::ToStartScreen),
        ("Show saves in Finder", Request::ShowFolder),
    ] {
        let mut game = window(desk());
        game.click("Game");
        let commands = game.click(item);
        let is_leaving = request == Request::ToStartScreen;
        assert_eq!(commands, if is_leaving { &PAUSE[..] } else { &[] });
        assert_eq!(game.shell.files.requests, [request]);
    }
}

#[test]
fn a_save_is_named_after_country_and_date_until_the_player_types() {
    let mut files = desk();
    files.dialog = Some(Dialog::Save(SaveDialog::default()));
    let mut game = window(files);
    let drawn = game.settled();
    // CAMPAIGN is 140 days old: 1836 is a leap year, and 31 + 29 + 31 + 30 = 121.
    assert!(drawn.shows("Britain 20 May 1836"));
    assert!(
        !drawn.shows("Autosave Britain 1"),
        "only the game writes these"
    );
    game.frame(vec![Event::Text("!".to_owned())]);
    game.click("Save");
    let name = "Britain 20 May 1836!".to_owned();
    let replace = false;
    assert_eq!(game.shell.files.requests, [Request::Save { name, replace }]);
}

#[test]
fn replacing_needs_a_second_click_on_the_same_name() {
    let mut files = desk();
    let name = "Before the Oregon crisis".to_owned();
    files.dialog = Some(Dialog::Save(SaveDialog {
        name: Some(name.clone()),
        state: SaveState::Confirming(name.clone()),
    }));
    let mut game = window(files.clone());
    game.click("Replace");
    let replace = true;
    assert_eq!(game.shell.files.requests, [Request::Save { name, replace }]);

    // Another save is clicked instead: the question starts anew.
    let mut game = window(files);
    game.click("Prussia 3 Sep 1841");
    let drawn = game.settled();
    assert!(drawn.shows("Save") && !drawn.shows("Replace"));
}

#[test]
fn only_what_can_be_loaded_has_a_button_for_it() {
    let mut files = desk();
    files.dialog = Some(Dialog::Load(LoadDialog::default()));
    let mut game = window(files);
    for spoiled in ["Britain 1 Jan 1837", "From another Mac"] {
        game.click(spoiled);
        game.click("Load");
        assert_eq!(game.shell.files.requests, [], "{spoiled}");
    }
    game.click("Before the Oregon crisis");
    game.click("Load");
    let name = "Before the Oregon crisis".to_owned();
    assert_eq!(game.shell.files.requests, [Request::Load(name)]);
}

#[test]
fn a_failed_autosave_stays_on_screen_and_offers_to_leave_only_who_was_leaving() {
    for was_leaving in [false, true] {
        let mut files = desk();
        files.notice = Some(Notice::AutosaveFailed {
            reason: "the disk is full".to_owned(),
            was_leaving,
        });
        let mut game = window(files);
        let drawn = game.settled();
        let after = if was_leaving {
            "You are still in your campaign."
        } else {
            "The earlier autosaves are unharmed. Next try in 5 minutes."
        };
        let text = format!("Autosave failed: the disk is full. {after}");
        assert!(drawn.shows(&text));
        assert_eq!(drawn.shows("Leave without saving"), was_leaving);
        if was_leaving {
            game.click("Leave without saving");
            assert_eq!(game.shell.files.requests, [Request::LeaveUnsaved]);
        }
        game.click("Dismiss");
        assert_eq!(game.shell.files.notice, None);
    }
}

#[test]
fn the_notice_of_a_save_goes_away_by_itself() {
    let mut files = desk();
    let since = Instant::now();
    let name = "Mine".to_owned();
    files.notice = Some(Notice::Saved { name, since });
    let mut game = window(files);
    assert!(game.settled().shows("Saved as “Mine”."));
    if let Some(Notice::Saved { since, .. }) = &mut game.shell.files.notice {
        *since -= Duration::from_secs(5);
    }
    assert!(!game.settled().shows("Saved as “Mine”."));
}
