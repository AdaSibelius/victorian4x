//! What the event log tells, and in which order.

use std::cmp::Reverse;

use defs::{Date, LogEntry};

use crate::alerts::Change;
use crate::facts::Facts;
use crate::shell::{EventFilter, OpenProblem, Screen, ShellState};

/// Put into words only when it is in sight or searched: a long campaign has thousands.
#[derive(Clone, Copy)]
pub enum Entry<'a> {
    Refusal(&'a str),
    Waiting(usize),
    Event(&'a LogEntry),
    Problem(&'a Change),
}

impl Entry<'_> {
    pub fn date(self, facts: Facts<'_>) -> Date {
        match self {
            Self::Refusal(_) | Self::Waiting(_) => facts.snapshot.date,
            Self::Event(entry) => entry.date,
            Self::Problem(change) => change.date,
        }
    }

    pub fn kind(self) -> EventFilter {
        match self {
            Self::Refusal(_) | Self::Waiting(_) => EventFilter::Orders,
            Self::Event(_) => EventFilter::Interrupts,
            Self::Problem(_) => EventFilter::Alerts,
        }
    }

    pub fn tag(self, facts: Facts<'_>) -> &'static str {
        match self {
            Self::Refusal(_) | Self::Waiting(_) => "Order",
            Self::Event(entry) if facts.event_subject(entry.interrupt).is_some() => "Diplomacy",
            Self::Event(_) => "Interrupt",
            Self::Problem(_) => "Alert",
        }
    }

    pub fn text(self, facts: Facts<'_>) -> String {
        match self {
            Self::Refusal(refusal) => format!("Order refused: {refusal}"),
            Self::Waiting(count) => format!("{count} order(s) queued for tomorrow."),
            Self::Event(entry) => facts.event(entry.interrupt),
            Self::Problem(change) => change.text.clone(),
        }
    }

    pub fn leads_somewhere(self, facts: Facts<'_>) -> bool {
        match self {
            Self::Refusal(_) | Self::Waiting(_) => false,
            Self::Event(entry) => facts.event_subject(entry.interrupt).is_some(),
            Self::Problem(_) => true,
        }
    }

    /// Go to what it is about.
    pub fn follow(self, facts: Facts<'_>, shell: &mut ShellState) {
        match self {
            Self::Refusal(_) | Self::Waiting(_) => {}
            Self::Event(entry) => {
                if let Some(subject) = facts.event_subject(entry.interrupt) {
                    shell.docked = Some(Screen::Diplomacy);
                    shell.select(subject);
                }
            }
            Self::Problem(change) => {
                shell.docked = Some(Screen::Cabinet);
                shell.groups.open_problem = Some(OpenProblem {
                    kind: change.kind,
                    part: None,
                });
            }
        }
    }
}

/// Orders first, then everything else, the newest first.
pub fn collect<'a>(facts: Facts<'a>, changes: &'a [Change], foreign_pacts: bool) -> Vec<Entry<'a>> {
    let snapshot = facts.snapshot;
    let mut rows = Vec::new();
    rows.extend(snapshot.refusal.as_deref().map(Entry::Refusal));
    if !snapshot.waiting.is_empty() {
        rows.push(Entry::Waiting(snapshot.waiting.len()));
    }
    let orders = rows.len();
    let events = snapshot.log.iter().rev();
    let events = events.filter(|entry| foreign_pacts || !facts.is_foreign_pact(entry.interrupt));
    rows.extend(events.map(Entry::Event));
    rows.extend(changes.iter().rev().map(Entry::Problem));
    rows[orders..].sort_by_key(|entry| Reverse(entry.date(facts)));
    rows
}

pub fn filter<'a>(
    facts: Facts<'_>,
    mut rows: Vec<Entry<'a>>,
    kind: EventFilter,
    search: &str,
) -> Vec<Entry<'a>> {
    let needle = search.trim().to_lowercase();
    let contains = |text: String| text.to_lowercase().contains(&needle);
    rows.retain(|row| {
        let kind_ok = kind == EventFilter::All || row.kind() == kind;
        let text_ok = needle.is_empty()
            || contains(row.text(facts))
            || contains(row.tag(facts).to_owned())
            || contains(row.date(facts).to_string());
        kind_ok && text_ok
    });
    rows
}
