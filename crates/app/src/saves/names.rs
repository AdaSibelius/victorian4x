//! What saves are called. The name of a file is the name that the player sees.

use defs::Date;

use super::{SaveEntry, Summary};
use crate::maps::Map;

const AUTOSAVE: &str = "Autosave";
/// As many autosaves are kept for each country on each map.
const AUTOSAVES: usize = 3;
/// File systems take 255 bytes, with the extension.
const LONGEST: usize = 200;

/// The name as it is saved, or why it cannot be one.
pub fn check_name(name: &str) -> Result<&str, &'static str> {
    let name = name.trim();
    if name.is_empty() {
        Err("Give the save a name.")
    } else if name.len() > LONGEST {
        Err("This name is too long.")
    } else if name.starts_with('.') {
        Err("A name cannot begin with a dot.")
    } else if name.contains(|it: char| matches!(it, '/' | '\\' | ':') || it.is_control()) {
        Err("A name cannot contain / \\ or :")
    } else if is_autosave(name) {
        Err("Names that begin with “Autosave” are for the game.")
    } else {
        Ok(name)
    }
}

pub fn is_autosave(name: &str) -> bool {
    let start = name.get(..AUTOSAVE.len());
    start.is_some_and(|start| start.eq_ignore_ascii_case(AUTOSAVE))
}

pub fn suggested_name(country: &str, date: Date) -> String {
    format!("{country} {date}")
}

/// The file for the next autosave of a campaign: a new one until there are enough, then the oldest.
pub fn next_autosave(campaign: &Summary, saves: &[SaveEntry]) -> String {
    let country = &campaign.country;
    let names = (1..=AUTOSAVES).map(|number| match campaign.map {
        Map::Earth => format!("{AUTOSAVE} {country} {number}"),
        map => format!("{AUTOSAVE} {country}, {} {number}", map.name()),
    });
    let written = |name: &String| {
        let file = saves.iter().find(|save| save.name == *name);
        file.map(|save| save.written)
    };
    let oldest = names.min_by_key(written);
    oldest.expect("there is more than one name")
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, SystemTime};

    use super::*;
    use crate::saves::Content;

    #[test]
    fn names_that_are_no_file_or_belong_to_the_game_are_refused() {
        for name in [
            "",
            "  ",
            ".hidden",
            "a/b",
            "a:b",
            "autosave Britain 1",
            "a\nb",
        ] {
            assert!(check_name(name).is_err(), "{name:?}");
        }
        assert!(check_name(&"é".repeat(101)).is_err(), "202 bytes");
        assert_eq!(check_name(" Før krigen "), Ok("Før krigen"));
        assert_eq!(check_name("Auto"), Ok("Auto"));
    }

    #[test]
    fn autosaves_take_turns_and_leave_those_of_other_campaigns_alone() {
        let britain = Summary {
            country: "Britain".to_owned(),
            map: Map::Earth,
            date: Date::CAMPAIGN_START,
        };
        let mut saves = Vec::new();
        let mut names = Vec::new();
        for minute in 0..5 {
            let name = next_autosave(&britain, &saves);
            saves.retain(|save: &SaveEntry| save.name != name);
            saves.push(SaveEntry {
                name: name.clone(),
                written: SystemTime::UNIX_EPOCH + Duration::from_secs(60 * minute),
                bytes: 0,
                content: Content::Unknown,
            });
            names.push(name);
        }
        let numbers = [1, 2, 3, 1, 2].map(|number| format!("Autosave Britain {number}"));
        assert_eq!(names, numbers);

        let small = Summary {
            map: Map::NorthAtlantic,
            ..britain
        };
        let name = next_autosave(&small, &saves);
        assert_eq!(name, "Autosave Britain, North Atlantic 1");
    }
}
