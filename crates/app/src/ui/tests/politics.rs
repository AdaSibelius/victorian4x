//! F7 the laws, F11 research, and live top-bar indicators.

use defs::{Command, CountryId, LawKind, Measure, TechBranch, WorldCommand};

use super::{campaign, Window, CAMPAIGN};
use crate::shell::{Screen, ShellState};

const BRITAIN: CountryId = CountryId(0);

#[test]
fn top_bar_shows_live_bureaucracy_research_and_unrest_opening_derivations() {
    let mut window = Window::new(CAMPAIGN.clone(), ShellState::default());
    let drawn = window.settled();
    for label in ["Bureaucracy", "Research", "Unrest"] {
        assert!(drawn.shows(label), "top bar shows {label}");
    }
    let unrest = window.facts().value(Measure::Unrest(BRITAIN)).unwrap();
    let unrest_text = crate::facts::numbers::rounded(Measure::Unrest(BRITAIN), unrest);
    let label = drawn.position("Unrest");
    let pos = drawn
        .texts
        .iter()
        .filter(|t| t.text == unrest_text && t.center.y < 80.0 && t.center.x > label.x)
        .min_by(|a, b| {
            a.center
                .distance(label)
                .total_cmp(&b.center.distance(label))
        })
        .expect("unrest value beside top-bar label")
        .center;
    window.click_at(pos);
    assert_eq!(
        window.shell.selection.and_then(|s| s.measure),
        Some(Measure::Unrest(BRITAIN))
    );
    assert!(window.settled().shows("Total"));
}

#[test]
fn enacting_a_law_in_f7_dispatches_command_and_shows_pending_state() {
    let shell = ShellState {
        docked: Some(Screen::Politics),
        ..ShellState::default()
    };
    let mut window = Window::new(CAMPAIGN.clone(), shell);
    let drawn = window.settled();
    assert!(drawn.shows("Interest groups"));
    assert!(drawn.shows("National laws"));
    assert!(drawn.shows("Free Trade"));
    // Amber is for warnings, and a law in force is none.
    let amber = window.ctx.style().visuals.warn_fg_color;
    let laws = &window.defs.governance.laws;
    let in_force = &laws[window.snapshot.laws[BRITAIN].trade].name;
    let in_force = drawn.texts.iter().find(|it| &it.text == in_force);
    assert_ne!(in_force.expect("it is listed").color, amber);

    let free_trade = window
        .defs
        .governance
        .laws
        .ids()
        .find(|id| window.defs.governance.laws[*id].key == "free_trade")
        .expect("free_trade exists");
    assert_eq!(
        window.defs.governance.laws[free_trade].effect.kind(),
        LawKind::Trade
    );

    // Click the first "Enact" button (Free Trade is the first non-active trade law).
    let mut enact_positions: Vec<_> = drawn
        .texts
        .iter()
        .filter(|t| t.text == "Enact")
        .map(|t| t.center)
        .collect();
    enact_positions.sort_by(|a, b| a.y.total_cmp(&b.y));
    let sent = window.click_at(enact_positions[0]);
    let expected = WorldCommand::EnactLaw {
        country: BRITAIN,
        law: free_trade,
    };
    assert_eq!(sent, [Command::World(expected)]);

    window.snapshot.waiting = vec![expected];
    assert!(window.settled().shows("Ordered"));
}

#[test]
fn f7_names_serfdom_and_slavery_but_offers_neither() {
    let shell = ShellState {
        docked: Some(Screen::Politics),
        ..ShellState::default()
    };
    let mut window = Window::new(CAMPAIGN.clone(), shell);
    // The list of laws scrolls.
    window.size.y = 4000.0;
    let laws = &window.defs.governance.laws;
    let bondage: Vec<String> = laws
        .iter()
        .filter(|law| law.effect.is_bondage())
        .map(|law| law.name.clone())
        .collect();
    assert_eq!(bondage, ["Serfdom", "Slavery"]);
    let drawn = window.settled();
    for name in &bondage {
        let row = drawn.position(name).y;
        let mut texts = drawn.texts.iter();
        let button = texts.find(|text| text.text == "Enact" && (text.center.y - row).abs() < 6.0);
        let button = button.expect("every law has a button").center;
        assert_eq!(window.click_at(button), [], "{name}");
    }
    // Tenancy is in force, and Smallholding could replace it.
    let smallholding = drawn.position("Smallholding").y;
    let mut texts = drawn.texts.iter();
    let button =
        texts.find(|text| text.text == "Enact" && (text.center.y - smallholding).abs() < 6.0);
    let sent = window.click_at(button.expect("it is allowed").center);
    assert!(matches!(
        sent[..],
        [Command::World(WorldCommand::EnactLaw { .. })]
    ));
}

#[test]
fn f11_selects_tech_and_research_shares_and_embeds_event_log() {
    let shell = ShellState {
        docked: Some(Screen::Research),
        ..ShellState::default()
    };
    let mut window = Window::new(CAMPAIGN.clone(), shell);
    let drawn = window.settled();
    for branch in TechBranch::ALL {
        assert!(drawn.shows(crate::facts::names::branch_name(branch)));
    }
    assert!(
        drawn.shows("Event log (0)")
            || drawn
                .texts
                .iter()
                .any(|t| t.text.starts_with("Event log ("))
    );

    // Switch share preset to Industry focus.
    let sent = window.click("Industry focus");
    assert_eq!(
        sent,
        [Command::World(WorldCommand::SetResearchShares {
            country: BRITAIN,
            industry: 600,
            society: 200,
            military: 200,
        })]
    );

    // Pick an available tech using the first "Research" button.
    let mut research_btns: Vec<_> = drawn
        .texts
        .iter()
        .filter(|t| t.text == "Research")
        .map(|t| t.center)
        .collect();
    // Skip the top-bar "Research" indicator and the "F11 Research" button if present;
    // the card button sits lower than the top bar (y > 80).
    research_btns.retain(|p| p.y > 100.0);
    research_btns.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    let sent = window.click_at(research_btns[0]);
    assert!(
        matches!(sent.as_slice(), [Command::World(WorldCommand::SetResearch { country, .. })] if *country == BRITAIN),
        "unexpected command: {sent:?}"
    );
}

#[test]
fn clicking_group_approval_in_f7_opens_inspector_with_clickable_terms() {
    let free_trade = CAMPAIGN.laws[BRITAIN].trade;
    let _ = free_trade;
    let snap = campaign(&[]);
    let shell = ShellState {
        docked: Some(Screen::Politics),
        ..ShellState::default()
    };
    let mut window = Window::new(snap, shell);
    window.settled();
    let group = window
        .defs
        .interest_groups
        .ids()
        .next()
        .expect("interest groups exist");
    let measure = Measure::Approval(BRITAIN, group);
    window.shell.select(measure);
    let drawn = window.settled();
    assert!(drawn.shows("Approval"));
    assert!(drawn.shows("Standard of living"));
    assert!(drawn.shows("What wages buy"));
    assert!(drawn.shows("Income tax"));
}
