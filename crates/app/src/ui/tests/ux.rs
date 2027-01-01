//! Command palette (`⌘K`), navigation history (`⌘[`/`⌘]`), live top bar, event log filter, and audio cues (D7).

use defs::{Command, CountryId, Date, Interrupt, LogEntry, Measure, NodeId};
use egui::{Event, Key, Modifiers};

use super::{Window, CAMPAIGN};
use crate::audio::{synthesize_wav, AudioCue, CueTracker};
use crate::facts::numbers::short;
use crate::selection::Subject;
use crate::shell::{EventFilter, MapLens, Screen, ShellState};
use crate::ui::palette;

const BRITAIN: CountryId = CountryId(0);
const LONDON: NodeId = NodeId(0);
const MANCHESTER: NodeId = NodeId(1);
const PARIS: NodeId = NodeId(4);

fn key_press(key: Key, modifiers: Modifiers) -> Vec<Event> {
    vec![
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        },
        Event::Key {
            key,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers,
        },
    ]
}

#[test]
fn command_palette_opens_searches_executes_and_avoids_focus_traps() {
    let mut window = Window::new(
        CAMPAIGN.clone(),
        ShellState {
            inspector_open: true,
            ..ShellState::default()
        },
    );
    window.settled();

    // `⌘K` opens palette.
    window.frame(key_press(Key::K, Modifiers::COMMAND));
    assert!(window.shell.palette_open);
    window.settled();

    // While palette is open, pressing Space must NOT leak to TogglePause.
    let space_cmds = window
        .frame(key_press(Key::Space, Modifiers::NONE))
        .commands;
    assert!(space_cmds.is_empty(), "Space leaked while palette was open");

    // Pressing Esc closes the palette without closing the underlying Inspector.
    window.frame(key_press(Key::Escape, Modifiers::NONE));
    assert!(!window.shell.palette_open);
    assert!(window.shell.inspector_open);

    // After closing with Esc, Space works immediately (no focus trap).
    let after_cmds = window
        .frame(key_press(Key::Space, Modifiers::NONE))
        .commands;
    assert_eq!(after_cmds, [Command::TogglePause]);

    // Toggling the palette closed with `⌘K` must also release focus immediately.
    window.frame(key_press(Key::K, Modifiers::COMMAND));
    window.settled();
    assert!(window.shell.palette_open);
    window.frame(key_press(Key::K, Modifiers::COMMAND));
    assert!(!window.shell.palette_open);
    let after_toggle = window
        .frame(key_press(Key::Space, Modifiers::NONE))
        .commands;
    assert_eq!(after_toggle, [Command::TogglePause]);

    // Reopen palette, filter to "Manchester", and press Enter to select it.
    window.frame(key_press(Key::K, Modifiers::COMMAND));
    window.shell.palette_query = "Place Manchester".to_owned();
    let matches = palette::entries(window.facts(), &window.shell.palette_query);
    assert!(!matches.is_empty());
    window.frame(key_press(Key::Enter, Modifiers::NONE));
    assert!(!window.shell.palette_open);
    assert_eq!(
        window.shell.selection,
        Some(Subject::Node(MANCHESTER).into())
    );

    // Verify palette can also switch map lenses.
    let lens_matches = palette::entries(window.facts(), "Freight load");
    assert!(lens_matches
        .iter()
        .any(|entry| entry.action == palette::PaletteAction::SetLens(MapLens::FreightLoad)));
}

#[test]
fn command_brackets_navigate_selection_history_back_and_forward() {
    let mut window = Window::new(CAMPAIGN.clone(), ShellState::default());
    window.shell.select(Subject::Node(LONDON));
    window.shell.select(Subject::Node(MANCHESTER));
    window.shell.select(Subject::Node(PARIS));
    window.settled();

    window.frame(key_press(Key::OpenBracket, Modifiers::COMMAND));
    assert_eq!(
        window.shell.selection,
        Some(Subject::Node(MANCHESTER).into())
    );

    window.frame(key_press(Key::OpenBracket, Modifiers::COMMAND));
    assert_eq!(window.shell.selection, Some(Subject::Node(LONDON).into()));

    // At the start of history, back stays on London.
    window.frame(key_press(Key::OpenBracket, Modifiers::COMMAND));
    assert_eq!(window.shell.selection, Some(Subject::Node(LONDON).into()));

    window.frame(key_press(Key::CloseBracket, Modifiers::COMMAND));
    assert_eq!(
        window.shell.selection,
        Some(Subject::Node(MANCHESTER).into())
    );

    // Selecting a new target truncates the old forward branch (Paris).
    window.shell.select(Subject::Country(BRITAIN));
    assert!(!window.shell.history.can_forward());
    window.frame(key_press(Key::OpenBracket, Modifiers::COMMAND));
    assert_eq!(
        window.shell.selection,
        Some(Subject::Node(MANCHESTER).into())
    );
}

#[test]
fn top_bar_shows_live_measures_that_open_derivations_and_clickable_alerts() {
    let mut window = Window::new(
        CAMPAIGN.clone(),
        ShellState {
            event_log_open: false,
            ..ShellState::default()
        },
    );
    let drawn = window.settled();

    let price_idx = Measure::PriceIndex(BRITAIN);
    let freight = Measure::NationalFreightLoad(BRITAIN);
    let sol = Measure::AverageStandardOfLiving(BRITAIN);

    for measure in [price_idx, freight, sol] {
        let value = window.facts().value(measure).expect("measure projected");
        let label = short(measure, value);
        assert!(
            drawn.shows(&label),
            "{measure:?} ({label}) shown in top bar"
        );
    }

    // Clicking the NationalFreightLoad value in the top bar opens its derivation.
    let freight_val = window.facts().value(freight).expect("freight load");
    let freight_text = short(freight, freight_val);
    let pos = drawn
        .texts
        .iter()
        .filter(|t| t.text == freight_text)
        .min_by(|a, b| a.center.y.total_cmp(&b.center.y))
        .expect("top bar freight text")
        .center;
    window.click_at(pos);
    assert_eq!(window.shell.selection, Some(freight.into()));
    assert!(window.shell.inspector_open);

    // The button of the Cabinet counts the alerts, and opens it.
    let alerts = crate::alerts::problems(window.facts()).len();
    assert_eq!(drawn.alerts_on("F1 Cabinet"), Some(alerts));
    window.click("F1 Cabinet");
    assert_eq!(window.shell.docked, Some(Screen::Cabinet));
}

#[test]
fn event_log_filters_by_category_and_search_text() {
    let mut snapshot = CAMPAIGN.clone();
    snapshot.log = std::sync::Arc::new(vec![LogEntry {
        date: Date::new(1837, 1, 1).expect("valid date"),
        interrupt: Interrupt::NewYear,
    }]);
    snapshot.refusal = Some("Not enough credit".to_owned());

    let mut window = Window::new(snapshot, ShellState::default());
    let all = window.settled();
    assert!(all.shows("A new year begins."));
    assert!(all.shows("Order refused: Not enough credit"));

    // Filter to Orders only: interrupts disappear.
    window.shell.event_filter = EventFilter::Orders;
    let orders_only = window.settled();
    assert!(orders_only.shows("Order refused: Not enough credit"));
    assert!(!orders_only.shows("A new year begins."));

    // Filter to Interrupts only: orders disappear.
    window.shell.event_filter = EventFilter::Interrupts;
    let interrupts_only = window.settled();
    assert!(interrupts_only.shows("A new year begins."));
    assert!(!interrupts_only.shows("Order refused: Not enough credit"));

    // Search text narrows rows and shows empty-filter message when nothing matches.
    window.shell.event_filter = EventFilter::All;
    window.shell.event_search = "zzznomatch".to_owned();
    let empty_match = window.settled();
    assert!(empty_match.shows("No events match the active filter."));
}

#[test]
fn audio_cues_detect_events_respect_mute_and_synthesize_valid_wav() {
    let mut tracker = CueTracker::default();
    let base = CAMPAIGN.clone();
    fn facts_of(snapshot: &defs::Snapshot) -> crate::facts::Facts<'_> {
        crate::facts::Facts {
            defs: &super::CHANNEL_1836,
            snapshot,
        }
    }

    // First observation establishes baseline with no startup chime.
    assert!(tracker.observe(facts_of(&base), 0, false).is_empty());

    // Interrupt + refusal fire when unmuted.
    let mut next = base.clone();
    std::sync::Arc::make_mut(&mut next.log).push(LogEntry {
        date: Date::new(1837, 1, 1).expect("valid date"),
        interrupt: Interrupt::NewYear,
    });
    next.refusal = Some("Cannot expand abroad".to_owned());
    let cues = tracker.observe(facts_of(&next), 0, false);
    assert_eq!(cues, [AudioCue::Interrupt, AudioCue::Refusal]);

    // Same snapshot repeated fires nothing (edge-triggered).
    assert!(tracker.observe(facts_of(&next), 0, false).is_empty());

    // Synthesized WAV buffers are valid RIFF/WAVE PCM payloads for all cues.
    for cue in [AudioCue::Interrupt, AudioCue::Alert, AudioCue::Refusal] {
        let wav = synthesize_wav(cue);
        assert!(wav.len() > 44);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
    }

    // Visible mute toggle in top bar toggles audio_muted cleanly.
    let mut window = Window::small(ShellState::default(), 0);
    assert!(!window.shell.audio_muted);
    window.click("🔊");
    assert!(window.shell.audio_muted);
    assert!(window.settled().shows("🔇"));
}

#[test]
fn another_campaign_shows_nothing_of_the_last_one() {
    let mut window = Window::new(CAMPAIGN.clone(), ShellState::default());
    window.shell.select(Subject::Node(PARIS));
    window.shell.toggle_screen(Screen::Markets);
    window.shell.event_search = "grain".to_owned();
    window.shell.audio_muted = true;
    window.shell.overlay_open = true;
    window.shell.files.folder = "~/Saves".into();
    window.settled();
    assert!(window.shell.problems.started() > 0, "it has had problems");

    window.shell.start_over();
    let shell = &window.shell;
    assert_eq!((&shell.selection, shell.docked), (&None, None));
    assert_eq!((shell.problems.started(), &*shell.event_search), (0, ""));
    // These belong to the app and not to the campaign.
    assert!(shell.audio_muted && shell.overlay_open);
    assert_eq!(shell.files.folder.to_str(), Some("~/Saves"));
}
