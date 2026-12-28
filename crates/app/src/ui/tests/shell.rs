//! Keys, panels, and the top bar.

use defs::{Command, TickSpeed};
use egui::{Event, Key, Modifiers, RawInput};

use super::Window;
use crate::shell::{DockSide, MapLens, Screen, ShellState};
use crate::ui::use_dark_theme;

fn key(key: Key, modifiers: Modifiers, repeat: bool) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat,
        modifiers,
    }
}

fn press(shell: &mut ShellState, pressed: Key, modifiers: Modifiers) -> Vec<Command> {
    let mut window = Window::small(shell.clone(), 0);
    let drawn = window.frame(vec![key(pressed, modifiers, false)]);
    *shell = window.shell;
    drawn.commands
}

#[test]
fn time_keys_send_the_documented_commands() {
    let set = |speed| vec![Command::SetSpeed(speed)];
    let cases = [
        (Key::Space, Modifiers::NONE, vec![Command::TogglePause]),
        (Key::Space, Modifiers::SHIFT, set(TickSpeed::RunToInterrupt)),
        (Key::Num1, Modifiers::NONE, set(TickSpeed::X1)),
        (Key::Num5, Modifiers::NONE, set(TickSpeed::X5)),
        // Reserved for the system and later shortcuts.
        (Key::Num5, Modifiers::COMMAND, vec![]),
    ];
    for (pressed, modifiers, expected) in cases {
        let commands = press(&mut ShellState::default(), pressed, modifiers);
        assert_eq!(commands, expected, "{modifiers:?} {pressed:?}");
    }
}

#[test]
fn screen_keys_open_switch_and_close_the_docked_pane() {
    let mut shell = ShellState::default();
    press(&mut shell, Key::F3, Modifiers::NONE);
    assert_eq!(shell.docked, Some(Screen::Markets));
    press(&mut shell, Key::F11, Modifiers::NONE);
    assert_eq!(shell.docked, Some(Screen::Research));
    press(&mut shell, Key::F2, Modifiers::NONE);
    assert_eq!(shell.docked, None);
    press(&mut shell, Key::F2, Modifiers::NONE);
    assert_eq!(shell.docked, None, "map focus never reopens a screen");
    press(&mut shell, Key::F1, Modifiers::NONE);
    press(&mut shell, Key::F1, Modifiers::NONE);
    assert_eq!(shell.docked, None);
}

#[test]
fn escape_closes_only_the_inspector() {
    let mut shell = ShellState {
        inspector_open: true,
        docked: Some(Screen::Treasury),
        ..ShellState::default()
    };
    press(&mut shell, Key::Escape, Modifiers::NONE);
    assert!(!shell.inspector_open);
    assert_eq!(shell.docked, Some(Screen::Treasury));
}

#[test]
fn holding_a_key_toggles_once() {
    let mut window = Window::small(ShellState::default(), 0);
    let held = vec![
        key(Key::F12, Modifiers::NONE, false),
        key(Key::F12, Modifiers::NONE, true),
    ];
    window.frame(held);
    assert!(window.shell.overlay_open);
}

#[test]
fn the_map_keeps_space_with_every_panel_open() {
    for dock_side in [DockSide::Beside, DockSide::Below] {
        let shell = ShellState {
            docked: Some(Screen::Forces),
            dock_side,
            lens: MapLens::Military,
            inspector_open: true,
            watch_list_open: true,
            sim_stopped: true,
            ..ShellState::default()
        };
        let mut window = Window::small(shell, 0);
        window.settled();
        let map = window.settled().map;
        assert!(map.x >= 200.0 && map.y >= 120.0, "{dock_side:?}: {map:?}");
    }
}

#[test]
fn new_log_entries_do_not_resize_the_map() {
    let mut window = Window::small(ShellState::default(), 0);
    let before = window.settled().map;
    window.snapshot = Window::small(ShellState::default(), 30).snapshot;
    assert_eq!(window.settled().map, before);
}

#[test]
fn time_buttons_send_the_same_commands_as_their_keys() {
    let mut window = Window::small(ShellState::default(), 0);
    let cases = [
        ("⏸", Command::TogglePause),
        ("1", Command::SetSpeed(TickSpeed::X1)),
        ("2", Command::SetSpeed(TickSpeed::X2)),
        ("3", Command::SetSpeed(TickSpeed::X3)),
        ("4", Command::SetSpeed(TickSpeed::X4)),
        ("5", Command::SetSpeed(TickSpeed::X5)),
        ("⏭", Command::SetSpeed(TickSpeed::RunToInterrupt)),
        ("+1 day", Command::StepDay),
    ];
    for (label, expected) in cases {
        assert_eq!(window.click(label), [expected], "{label}");
    }
}

#[test]
fn escape_closes_an_open_menu_before_the_inspector() {
    let shell = ShellState {
        inspector_open: true,
        ..ShellState::default()
    };
    let mut window = Window::small(shell, 0);
    window.click(MapLens::Political.label());
    // Without the release, egui reports the second press as a repeat of a held key.
    let escape = || {
        let press = key(Key::Escape, Modifiers::NONE, false);
        let mut release = press.clone();
        if let Event::Key { pressed, .. } = &mut release {
            *pressed = false;
        }
        vec![press, release]
    };

    let menu = window.frame(Vec::new());
    menu.position(MapLens::Shortage.label());
    window.frame(escape());
    assert!(window.shell.inspector_open);

    window.frame(escape());
    assert!(!window.shell.inspector_open);
}

#[test]
fn the_newest_event_is_on_top() {
    let drawn = Window::small(ShellState::default(), 3).settled();
    assert!(drawn.position("1 Jan 1838").y < drawn.position("1 Jan 1837").y);
}

#[test]
fn a_light_system_still_gets_a_dark_window_and_title_bar() {
    let ctx = egui::Context::default();
    use_dark_theme(&ctx);
    let input = RawInput {
        system_theme: Some(egui::Theme::Light),
        ..Default::default()
    };
    let output = ctx.run(input, |ctx| assert!(ctx.style().visuals.dark_mode));
    let commands = &output.viewport_output[&egui::ViewportId::ROOT].commands;
    let title_bar = egui::ViewportCommand::SetTheme(egui::SystemTheme::Dark);
    assert!(commands.contains(&title_bar), "{commands:?}");
}
