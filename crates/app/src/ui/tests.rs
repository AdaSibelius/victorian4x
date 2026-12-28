//! Runs the real shell headlessly with synthetic key presses.

use defs::{Command, Date, TickSpeed};
use egui::{Event, Key, Modifiers, RawInput};
use sim::World;

use super::{show, MIN_WINDOW_SIZE};
use crate::shell::{DockSide, MapLens, Screen, ShellState};

fn key(key: Key, modifiers: Modifiers, repeat: bool) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat,
        modifiers,
    }
}

/// Draw one frame in which `events` arrive, at a date with `log_years` new years behind it.
/// Returns the commands and the space left for the map.
fn frame_after(
    log_years: usize,
    ctx: &egui::Context,
    shell: &mut ShellState,
    events: Vec<Event>,
) -> (Vec<Command>, egui::Vec2) {
    let mut world = World::new(Date::CAMPAIGN_START);
    for _ in 0..log_years * 366 {
        world.tick_day();
    }
    let snapshot = world.snapshot(TickSpeed::Pause);
    let input = RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, MIN_WINDOW_SIZE)),
        events,
        ..Default::default()
    };
    let mut result = Default::default();
    let _ = ctx.run(input, |ctx| {
        let commands = show(ctx, shell, &snapshot);
        result = (commands, ctx.available_rect().size());
    });
    result
}

fn frame(
    ctx: &egui::Context,
    shell: &mut ShellState,
    events: Vec<Event>,
) -> (Vec<Command>, egui::Vec2) {
    frame_after(1, ctx, shell, events)
}

fn press(shell: &mut ShellState, pressed: Key, modifiers: Modifiers) -> Vec<Command> {
    let ctx = egui::Context::default();
    frame(&ctx, shell, vec![key(pressed, modifiers, false)]).0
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
    let ctx = egui::Context::default();
    let mut shell = ShellState::default();
    let held = vec![
        key(Key::F12, Modifiers::NONE, false),
        key(Key::F12, Modifiers::NONE, true),
    ];
    frame(&ctx, &mut shell, held);
    assert!(shell.overlay_open);
}

#[test]
fn the_map_keeps_space_with_every_panel_open() {
    for dock_side in [DockSide::Beside, DockSide::Below] {
        let ctx = egui::Context::default();
        let mut shell = ShellState {
            docked: Some(Screen::Forces),
            dock_side,
            lens: MapLens::Military,
            inspector_open: true,
            watch_list_open: true,
            sim_stopped: true,
            ..ShellState::default()
        };
        let mut map = egui::Vec2::ZERO;
        for _ in 0..30 {
            map = frame(&ctx, &mut shell, Vec::new()).1;
        }
        assert!(map.x >= 200.0 && map.y >= 120.0, "{dock_side:?}: {map:?}");
    }
}

#[test]
fn new_log_entries_do_not_resize_the_map() {
    let ctx = egui::Context::default();
    let mut shell = ShellState::default();
    let maps = [0, 0, 1, 30, 30].map(|years| frame_after(years, &ctx, &mut shell, Vec::new()).1);
    assert_eq!(maps[1], maps[4], "{maps:?}");
}
