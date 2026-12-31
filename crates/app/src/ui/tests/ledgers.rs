//! The management screens on the shipped scenario.

use super::{Drawn, Text, Window, CAMPAIGN};
use crate::facts::numbers::rounded;
use crate::shell::{DockSide, Groups, Scope, Screen, ShellState};

const LEDGERS: [Screen; 7] = [
    Screen::Cabinet,
    Screen::Companies,
    Screen::Markets,
    Screen::Production,
    Screen::Logistics,
    Screen::Population,
    Screen::Treasury,
];

fn ledger(screen: Screen, scope: Scope) -> Window {
    let shell = ShellState {
        docked: Some(screen),
        dock_side: DockSide::Below,
        scope,
        inspector_open: true,
        event_log_open: false,
        ..ShellState::default()
    };
    Window::new(CAMPAIGN.clone(), shell)
}

/// The texts of the docked pane, below its title and left of the Inspector.
pub fn pane(drawn: &Drawn, screen: Screen) -> Vec<Text> {
    // Columns and buttons below may read the same as the title of a screen.
    let titles = drawn
        .texts
        .iter()
        .filter(|text| text.text == screen.title());
    let title = titles.min_by(|a, b| a.center.y.total_cmp(&b.center.y));
    let title = title.expect("the screen is open");
    // The button that opens it is in the top bar.
    let inspector = drawn.texts.iter().filter(|text| text.text == "Inspector");
    let inspector = inspector.max_by(|a, b| a.center.y.total_cmp(&b.center.y));
    let right = inspector.expect("Inspector").center.x - 40.0;
    let texts = drawn.texts.iter().filter(|text| {
        let center = text.center;
        center.y > title.center.y + 12.0 && center.x >= title.x.min && center.x < right
    });
    texts.cloned().collect()
}

pub fn is_number(text: &Text) -> bool {
    let is_part = |c: char| c.is_ascii_digit() || "£%.,+−".contains(c);
    !text.text.is_empty() && text.text.chars().all(is_part)
}

#[test]
fn clicking_any_number_of_a_ledger_opens_its_derivation() {
    for screen in LEDGERS {
        let mut window = ledger(screen, Scope::Ours);
        let link = window.ctx.style().visuals.hyperlink_color;
        let drawn = window.settled();
        let numbers = pane(&drawn, screen).into_iter().filter(is_number);
        let (numbers, plain): (Vec<_>, Vec<_>) = numbers.partition(|text| text.color == link);
        assert!(numbers.len() >= 10, "{screen:?} shows {}", numbers.len());
        // Only the fields for taxes and tariffs show a number that is not a link.
        if screen != Screen::Treasury {
            assert!(plain.is_empty(), "{screen:?}: {plain:?}");
        }
        for number in numbers.iter().step_by(numbers.len().div_ceil(25)) {
            window.shell.selection = None;
            window.click_at(number.center);
            let measure = window.shell.selection.and_then(|chosen| chosen.measure);
            let measure = measure.unwrap_or_else(|| panic!("{screen:?}: {number:?}"));
            let figure = window
                .facts()
                .figure(measure)
                .expect("a shown number exists");
            assert_eq!(rounded(measure, figure.value), number.text);
            let total: f64 = figure.terms.iter().map(|term| term.amount).sum();
            assert!((total - figure.value).abs() < 0.01, "{measure:?}");
        }
    }
}

#[test]
fn no_ledger_has_a_number_missing() {
    for screen in LEDGERS {
        for scope in [Scope::Ours, Scope::World] {
            let texts = pane(&ledger(screen, scope).settled(), screen);
            let missing = texts.iter().filter(|text| text.text == "–").count();
            assert_eq!(missing, 0, "{screen:?} {scope:?}");
        }
    }
}

#[test]
fn ledgers_list_the_own_country_until_asked_for_the_world() {
    let mut window = ledger(Screen::Population, Scope::Ours);
    // High enough for everyone.
    window.shell.dock_side = DockSide::Beside;
    window.shell.groups = Groups::flat();
    let drawn = window.settled();
    let in_pane = |drawn: &Drawn, name: &str| {
        pane(drawn, Screen::Population)
            .iter()
            .any(|text| text.text == name)
    };
    assert!(in_pane(&drawn, "London") && !in_pane(&drawn, "Paris"));
    window.click("World");
    let drawn = window.settled();
    assert!(in_pane(&drawn, "London") && in_pane(&drawn, "Paris"));
}

#[test]
fn clicking_a_column_title_sorts_by_it_largest_first() {
    let mut window = ledger(Screen::Markets, Scope::Ours);
    window.shell.groups = Groups::flat();
    window.click("Price");
    let drawn = window.settled();
    let title = drawn.position("Price ⏷");
    let texts = pane(&drawn, Screen::Markets).into_iter();
    let mut prices: Vec<_> = texts
        .filter(|text| (text.center.x - title.x).abs() < 30.0 && text.text.starts_with('£'))
        .collect();
    prices.sort_by(|a, b| a.center.y.total_cmp(&b.center.y));
    let prices = prices.iter().map(|text| text.text[2..].replace(',', ""));
    let prices: Vec<f64> = prices.map(|text| text.parse().expect("a price")).collect();
    assert!(prices.len() > 5 && prices[0] > prices[5], "{prices:?}");
    assert!(prices.is_sorted_by(|a, b| a >= b), "{prices:?}");
}

#[test]
fn an_alert_opens_the_screen_that_can_fix_it() {
    let mut window = ledger(Screen::Cabinet, Scope::Ours);
    let player = window.facts().player().expect("Britain is there");
    let debt = defs::Measure::DebtYears(player);
    let figure = window.snapshot.figures.get_mut(&debt);
    figure.expect("a debt, perhaps of 0").value = 500.0;

    let drawn = window.settled();
    let row = drawn.position("Deep in debt").y;
    let mut buttons = pane(&drawn, Screen::Cabinet).into_iter();
    let button = buttons.rfind(|text| text.text == "Treasury" && (text.center.y - row).abs() < 8.0);
    window.click_at(button.expect("a button in its row").center);
    assert_eq!(window.shell.docked, Some(Screen::Treasury));
    let chosen = window.shell.selection.expect("the debt is selected");
    assert_eq!(chosen.measure, Some(debt));
}
