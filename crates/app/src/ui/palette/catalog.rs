//! Searchable catalog of screens, map lenses, entities, and actions for the `⌘K` palette.

use defs::{TreatyPhase, WarPhase};

use crate::facts::Facts;
use crate::selection::{Selection, Subject};
use crate::shell::{MapLens, Screen};

const MAX_RESULTS: usize = 36;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaletteAction {
    OpenScreen(Screen),
    MapFocus,
    SetLens(MapLens),
    Select(Selection),
    TogglePause,
    FitMap,
    ToggleMute,
    ToggleWatchList,
    ToggleEventLog,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaletteEntry {
    pub category: &'static str,
    pub label: String,
    pub hint: String,
    pub action: PaletteAction,
}

/// All matching palette items for `query`, ranked with prefix matches first.
pub fn entries(facts: Facts<'_>, query: &str) -> Vec<PaletteEntry> {
    let tokens: Vec<String> = query
        .split_whitespace()
        .map(str::to_lowercase)
        .filter(|token| !token.is_empty())
        .collect();

    let mut all = build_catalog(facts);
    if !tokens.is_empty() {
        all.retain(|entry| matches_tokens(entry, &tokens));
        all.sort_by_key(|entry| rank(entry, &tokens));
    }
    all.truncate(MAX_RESULTS);
    all
}

fn build_catalog(facts: Facts<'_>) -> Vec<PaletteEntry> {
    let mut items = Vec::new();
    for screen in Screen::ALL {
        items.push(PaletteEntry {
            category: "Screen",
            label: screen.title().to_owned(),
            hint: screen.key().name().to_owned(),
            action: PaletteAction::OpenScreen(screen),
        });
    }
    items.push(action(
        "Screen",
        "Only the map",
        "M",
        PaletteAction::MapFocus,
    ));
    for lens in MapLens::ALL {
        items.push(PaletteEntry {
            category: "Lens",
            label: lens.label().to_owned(),
            hint: "Map lens".to_owned(),
            action: PaletteAction::SetLens(lens),
        });
    }
    for id in facts.defs.scenario.countries.ids() {
        items.push(entity("Country", facts.country(id), Subject::Country(id)));
    }
    for id in facts.defs.scenario.nodes.ids() {
        items.push(entity("Place", facts.node(id), Subject::Node(id)));
    }
    for id in facts.defs.goods.ids() {
        items.push(entity("Good", facts.good(id), Subject::Good(id)));
    }
    for id in facts.snapshot.buildings.ids() {
        items.push(entity(
            "Building",
            facts.building(id),
            Subject::Building(id),
        ));
    }
    for id in facts.snapshot.links.ids() {
        items.push(entity("Link", facts.link(id), Subject::Link(id)));
    }
    for id in facts.snapshot.companies.ids() {
        if facts.snapshot.companies[id].is_open {
            items.push(entity("Company", facts.company(id), Subject::Company(id)));
        }
    }
    for id in facts.inhabited_pops() {
        items.push(entity("Pop", facts.pop(id), Subject::Pop(id)));
    }
    for id in facts.defs.interest_groups.ids() {
        items.push(entity(
            "Interest group",
            &facts.defs.interest_groups[id].name,
            Subject::InterestGroup(id),
        ));
    }
    for id in facts.defs.techs.ids() {
        items.push(entity(
            "Tech",
            &facts.defs.techs[id].name,
            Subject::Tech(id),
        ));
    }
    for id in facts.snapshot.designs.ids() {
        items.push(entity("Design", facts.design(id), Subject::Design(id)));
    }
    for id in facts.snapshot.formations.ids() {
        items.push(entity("Force", facts.formation(id), Subject::Formation(id)));
    }
    for id in facts.snapshot.treaties.ids() {
        if facts.snapshot.treaties[id].phase != TreatyPhase::Over {
            items.push(entity("Treaty", facts.treaty(id), Subject::Treaty(id)));
        }
    }
    for id in facts.snapshot.wars.ids() {
        if facts.snapshot.wars[id].phase != WarPhase::Over {
            items.push(entity("Conflict", facts.war(id), Subject::War(id)));
        }
    }
    for id in facts.snapshot.fronts.ids() {
        if facts.snapshot.fronts[id].open {
            items.push(entity("Front", facts.front(id), Subject::Front(id)));
        }
    }
    items.extend([
        action(
            "Action",
            "Pause or resume",
            "Space",
            PaletteAction::TogglePause,
        ),
        action(
            "Action",
            "Fit the map into view",
            "Map",
            PaletteAction::FitMap,
        ),
        action(
            "Action",
            "Turn sound on or off",
            "Sound",
            PaletteAction::ToggleMute,
        ),
        action(
            "Action",
            "Show or hide the watch list",
            "Panel",
            PaletteAction::ToggleWatchList,
        ),
        action(
            "Action",
            "Show or hide the event log",
            "Panel",
            PaletteAction::ToggleEventLog,
        ),
    ]);
    items
}

fn entity(category: &'static str, label: impl Into<String>, subject: Subject) -> PaletteEntry {
    PaletteEntry {
        category,
        label: label.into(),
        hint: "Inspect".to_owned(),
        action: PaletteAction::Select(subject.into()),
    }
}

fn action(category: &'static str, label: &str, hint: &str, action: PaletteAction) -> PaletteEntry {
    PaletteEntry {
        category,
        label: label.to_owned(),
        hint: hint.to_owned(),
        action,
    }
}

fn matches_tokens(entry: &PaletteEntry, tokens: &[String]) -> bool {
    let hay = format!(
        "{} {} {}",
        entry.category.to_lowercase(),
        entry.label.to_lowercase(),
        entry.hint.to_lowercase()
    );
    tokens.iter().all(|token| hay.contains(token.as_str()))
}

fn rank(entry: &PaletteEntry, tokens: &[String]) -> (u8, usize) {
    let lower = entry.label.to_lowercase();
    let starts = tokens
        .first()
        .is_some_and(|first| lower.starts_with(first.as_str()));
    (u8::from(!starts), lower.len())
}
