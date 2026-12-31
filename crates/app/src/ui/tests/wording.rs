//! All screens say the same thing with the same words and signs.

use super::{Window, CAMPAIGN};
use crate::selection::Subject;
use crate::shell::{MapLens, Screen, ShellState};

/// What the player sees with this open, all lists at their full length.
fn texts(shell: ShellState) -> Vec<String> {
    let mut window = Window::new(CAMPAIGN.clone(), shell);
    window.size.y = 4000.0;
    let drawn = window.settled();
    drawn.texts.into_iter().map(|text| text.text).collect()
}

fn every_view() -> Vec<ShellState> {
    let screens = Screen::ALL.map(|screen| ShellState {
        docked: Some(screen),
        ..ShellState::default()
    });
    let lenses = MapLens::ALL.map(|lens| ShellState {
        lens,
        ..ShellState::default()
    });
    let subjects = [
        Subject::Node(defs::NodeId(0)),
        Subject::Country(defs::CountryId(0)),
        Subject::Building(defs::BuildingId(0)),
        Subject::Tech(defs::TechId(0)),
    ];
    let selected = subjects.map(|subject| {
        let mut shell = ShellState::default();
        shell.select(subject);
        shell
    });
    screens.into_iter().chain(lenses).chain(selected).collect()
}

#[test]
fn a_place_is_never_called_a_node() {
    for shell in every_view() {
        for text in texts(shell) {
            let mut words = text.split(|letter: char| !letter.is_alphabetic());
            let is_node = |word: &str| matches!(word.to_lowercase().as_str(), "node" | "nodes");
            assert!(!words.any(is_node), "{text}");
        }
    }
}

#[test]
fn back_and_forward_look_the_same_on_all_screens() {
    for shell in every_view() {
        for text in texts(shell) {
            assert!(!text.contains(['◀', '▶', '◂', '▸']), "{text}");
        }
    }
}
