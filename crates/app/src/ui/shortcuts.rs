//! Keyboard shortcuts of the shell.

use defs::{Command, TickSpeed};
use egui::{Event, Key, Modifiers};

use crate::shell::{Screen, ShellState};

const SPEED_KEYS: [Key; 5] = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5];

enum Shortcut {
    Sim(Command),
    ToggleScreen(Screen),
    MapFocus,
    ToggleOverlay,
    CloseInspector,
    TogglePalette,
    NavBack,
    NavForward,
}

pub fn handle(ctx: &egui::Context, shell: &mut ShellState, commands: &mut Vec<Command>) {
    let typing = ctx.wants_keyboard_input();
    let popup_open = egui::Popup::is_any_open(ctx);
    let palette_open = shell.palette_open;
    let mut pressed = Vec::new();
    ctx.input_mut(|input| {
        input.events.retain(|event| {
            let Event::Key {
                key,
                pressed: true,
                repeat,
                modifiers,
                ..
            } = event
            else {
                return true;
            };
            // `⌘K` toggles the palette from anywhere, including focused text fields.
            if *key == Key::K && *modifiers == Modifiers::COMMAND {
                if !repeat {
                    pressed.push(Shortcut::TogglePalette);
                }
                return false;
            }
            // While typing or using the palette, leave non-command keys to the active input.
            if palette_open || typing {
                return true;
            }
            if popup_open && *key == Key::Escape {
                return true;
            }
            let Some(shortcut) = shortcut_for(*key, *modifiers) else {
                return true;
            };
            // Holding a key must not flicker its toggle.
            if !repeat {
                pressed.push(shortcut);
            }
            false
        });
    });
    for shortcut in pressed {
        match shortcut {
            Shortcut::Sim(command) => commands.push(command),
            Shortcut::ToggleScreen(screen) => shell.toggle_screen(screen),
            Shortcut::MapFocus => shell.docked = None,
            Shortcut::ToggleOverlay => shell.overlay_open = !shell.overlay_open,
            Shortcut::CloseInspector => shell.inspector_open = false,
            Shortcut::TogglePalette => {
                if shell.palette_open {
                    ctx.memory_mut(|memory| memory.surrender_focus(super::palette::input_id()));
                    shell.close_palette();
                } else {
                    shell.open_palette();
                }
            }
            Shortcut::NavBack => {
                shell.navigate_back();
            }
            Shortcut::NavForward => {
                shell.navigate_forward();
            }
        }
    }
}

fn shortcut_for(key: Key, modifiers: Modifiers) -> Option<Shortcut> {
    if modifiers == Modifiers::COMMAND {
        return match key {
            Key::OpenBracket => Some(Shortcut::NavBack),
            Key::CloseBracket => Some(Shortcut::NavForward),
            _ => None,
        };
    }
    if key == Key::Space && modifiers == Modifiers::SHIFT {
        let run = Command::SetSpeed(TickSpeed::RunToInterrupt);
        return Some(Shortcut::Sim(run));
    }
    if modifiers.any() {
        return None;
    }
    match key {
        Key::Space => Some(Shortcut::Sim(Command::TogglePause)),
        Key::F2 => Some(Shortcut::MapFocus),
        Key::F12 => Some(Shortcut::ToggleOverlay),
        Key::Escape => Some(Shortcut::CloseInspector),
        _ => speed_for(key)
            .map(|speed| Shortcut::Sim(Command::SetSpeed(speed)))
            .or_else(|| screen_for(key).map(Shortcut::ToggleScreen)),
    }
}

fn speed_for(key: Key) -> Option<TickSpeed> {
    let index = SPEED_KEYS.iter().position(|speed_key| *speed_key == key)?;
    Some(TickSpeed::NUMBERED[index])
}

fn screen_for(key: Key) -> Option<Screen> {
    Screen::ALL.into_iter().find(|screen| screen.key() == key)
}
