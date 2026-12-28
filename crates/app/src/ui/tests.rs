//! Runs the real shell headlessly with synthetic key presses.

use std::sync::Arc;

use defs::{Command, Date, Defs, TickSpeed};
use egui::{Event, Key, Modifiers, RawInput};
use sim::World;

use super::{show, use_dark_theme, MIN_WINDOW_SIZE};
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

#[derive(Default)]
struct Drawn {
    commands: Vec<Command>,
    /// Space the panels leave for the map.
    map: egui::Vec2,
    texts: Vec<(String, egui::Pos2)>,
}

impl Drawn {
    /// Center of the only text on screen that reads exactly `text`.
    fn position(&self, text: &str) -> egui::Pos2 {
        let mut found = self.texts.iter().filter(|(shown, _)| shown == text);
        let (_, position) = found.next().unwrap_or_else(|| panic!("{text:?} is shown"));
        assert!(found.next().is_none(), "{text:?} is shown once");
        *position
    }
}

/// Draw one frame in which `events` arrive, with `years` new years in the event log.
fn frame_after(
    years: usize,
    ctx: &egui::Context,
    shell: &mut ShellState,
    events: Vec<Event>,
) -> Drawn {
    let mut world = World::new(Arc::new(Defs::empty(Date::CAMPAIGN_START)), 0);
    for _ in 0..years * 366 {
        world.tick_day();
    }
    let snapshot = world.snapshot(TickSpeed::Pause);
    let input = RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, MIN_WINDOW_SIZE)),
        events,
        ..Default::default()
    };
    let mut drawn = Drawn::default();
    let output = ctx.run(input, |ctx| {
        drawn.commands = show(ctx, shell, &snapshot);
        drawn.map = ctx.available_rect().size();
    });
    drawn.texts = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => {
                let center = text.pos + text.galley.rect.center().to_vec2();
                Some((text.galley.text().to_owned(), center))
            }
            _ => None,
        })
        .collect();
    drawn
}

fn frame(ctx: &egui::Context, shell: &mut ShellState, events: Vec<Event>) -> Drawn {
    frame_after(1, ctx, shell, events)
}

/// Click the text `label` as a mouse would, returning the commands it caused.
fn click(ctx: &egui::Context, shell: &mut ShellState, label: &str) -> Vec<Command> {
    // Some widgets stay invisible for the one frame in which egui first measures them.
    frame(ctx, shell, Vec::new());
    let pos = frame(ctx, shell, Vec::new()).position(label);
    let button = |pressed| Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    [Event::PointerMoved(pos), button(true), button(false)]
        .into_iter()
        .flat_map(|event| frame(ctx, shell, vec![event]).commands)
        .collect()
}

fn press(shell: &mut ShellState, pressed: Key, modifiers: Modifiers) -> Vec<Command> {
    let ctx = egui::Context::default();
    frame(&ctx, shell, vec![key(pressed, modifiers, false)]).commands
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
            map = frame(&ctx, &mut shell, Vec::new()).map;
        }
        assert!(map.x >= 200.0 && map.y >= 120.0, "{dock_side:?}: {map:?}");
    }
}

#[test]
fn new_log_entries_do_not_resize_the_map() {
    let ctx = egui::Context::default();
    let mut shell = ShellState::default();
    let maps = [0, 0, 1, 30, 30].map(|years| frame_after(years, &ctx, &mut shell, Vec::new()).map);
    assert_eq!(maps[1], maps[4], "{maps:?}");
}

#[test]
fn time_buttons_send_the_same_commands_as_their_keys() {
    let ctx = egui::Context::default();
    let mut shell = ShellState::default();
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
        assert_eq!(click(&ctx, &mut shell, label), [expected], "{label}");
    }
}

#[test]
fn escape_closes_an_open_menu_before_the_inspector() {
    let ctx = egui::Context::default();
    let mut shell = ShellState {
        inspector_open: true,
        ..ShellState::default()
    };
    click(&ctx, &mut shell, MapLens::Political.label());
    // Without the release, egui reports the second press as a repeat of a held key.
    let escape = || {
        let press = key(Key::Escape, Modifiers::NONE, false);
        let mut release = press.clone();
        if let Event::Key { pressed, .. } = &mut release {
            *pressed = false;
        }
        vec![press, release]
    };

    let menu = frame(&ctx, &mut shell, Vec::new());
    menu.position(MapLens::Shortage.label());
    frame(&ctx, &mut shell, escape());
    assert!(shell.inspector_open);

    frame(&ctx, &mut shell, escape());
    assert!(!shell.inspector_open);
}

#[test]
fn the_newest_event_is_on_top() {
    let ctx = egui::Context::default();
    let mut shell = ShellState::default();
    frame_after(3, &ctx, &mut shell, Vec::new());
    let drawn = frame_after(3, &ctx, &mut shell, Vec::new());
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
