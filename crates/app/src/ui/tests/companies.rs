//! F2, and what other screens say about companies.

use defs::{Command, CompanyId, Measure, WorldCommand};

use super::ledgers::pane;
use super::{Window, CAMPAIGN};
use crate::selection::Subject;
use crate::shell::{DockSide, Scope, Screen, ShellState};

fn screen(docked: Screen, scope: Scope) -> Window {
    let shell = ShellState {
        docked: Some(docked),
        dock_side: DockSide::Below,
        scope,
        inspector_open: true,
        event_log_open: false,
        ..ShellState::default()
    };
    Window::new(CAMPAIGN.clone(), shell)
}

/// A company of ours, and whether it carries freight.
fn ours(window: &Window, carrier: bool) -> CompanyId {
    let facts = window.facts();
    let companies = &facts.snapshot.companies;
    let mut ids = companies
        .ids()
        .filter(|id| companies[*id].is_open && companies[*id].industry.is_none() == carrier);
    ids.find(|id| facts.is_our_company(*id))
        .expect("Britain has one")
}

#[test]
fn f2_lists_our_companies_and_on_request_those_of_the_world() {
    let mut window = screen(Screen::Companies, Scope::Ours);
    let named = |window: &mut Window, name: &str| {
        let texts = pane(&window.settled(), Screen::Companies);
        texts.iter().any(|text| text.text == name)
    };
    assert!(named(&mut window, "Carriers of Britain"));
    assert!(!named(&mut window, "Carriers of France"));
    window.shell.scope = Scope::World;
    assert!(named(&mut window, "Carriers of France"));
}

#[test]
fn a_charter_is_granted_once_for_an_industry() {
    let mut window = screen(Screen::Companies, Scope::Ours);
    let company = ours(&window, false);
    window.shell.select(Subject::Company(company));
    window.shell.docked = None;
    let country = window.facts().player().expect("Britain is there");
    let order = WorldCommand::GrantCharter { country, company };
    assert_eq!(window.click("Grant"), [Command::World(order)]);

    window.snapshot.waiting.push(order);
    assert_eq!(window.click("Grant"), [], "one charter for each industry");
}

#[test]
fn carriers_have_no_industry_to_charter() {
    let mut window = screen(Screen::Companies, Scope::Ours);
    let carrier = ours(&window, true);
    window.shell.select(Subject::Company(carrier));
    window.shell.docked = None;
    assert!(!window.settled().shows("Grant"));
}

#[test]
fn a_company_is_known_by_what_it_runs_and_a_link_by_who_runs_it() {
    let window = screen(Screen::Logistics, Scope::Ours);
    let facts = window.facts();
    let carrier = ours(&window, true);
    let links = facts.snapshot.links.ids();
    let run: Vec<_> = links
        .filter(|link| facts.carriers_of(*link).contains(&carrier))
        .collect();
    let subject = Subject::Company(carrier);
    assert!(!run.is_empty(), "Britain has canals and sea lanes");
    assert!(run.iter().all(|link| subject.highlights_link(facts, *link)));

    let groups = crate::ui::inspector::links::groups(facts, Subject::Link(run[0]));
    let mut rows = groups.iter().flat_map(|(_, rows)| rows);
    assert!(rows.any(|(row, _)| *row == subject));
    let groups = crate::ui::inspector::links::groups(facts, subject);
    let mut rows = groups.iter().flat_map(|(_, rows)| rows);
    let earned = Measure::LinkEarnings(run[0]);
    assert!(rows.any(|row| *row == (Subject::Link(run[0]), Some(earned))));
}
