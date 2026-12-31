//! The tables of F2 and F4 to F6 fit into the window that the app opens.

use std::sync::Arc;

use defs::{
    BuildingTypeId, CompanyRow, Figure, GoodId, IndustryId, LinkModeId, Measure, NodeId,
    ProfessionId, Snapshot,
};

use crate::shell::{
    BuildingsBy, CompaniesBy, Groups, OpenBuildings, OpenCompanies, OpenLinks, OpenPops, PopsBy,
    Scope, Screen, ShellState,
};
use crate::ui::tests::earth_map::{EARTH_1836, EARTH_SNAPSHOT};
use crate::ui::tests::ledgers::is_number;
use crate::ui::tests::Window;
use crate::ui::use_theme;

/// Every table of the four screens, with what stands in its last column.
fn tables() -> Vec<(Screen, Groups, &'static str)> {
    let industries = Groups {
        companies_by: CompaniesBy::Industry,
        ..Groups::default()
    };
    let places = Groups {
        buildings_by: BuildingsBy::Place,
        pops_by: PopsBy::Place,
        ..Groups::default()
    };
    let opened = Groups {
        open_companies: Some(OpenCompanies(Some(IndustryId(0)))),
        open_buildings: Some(OpenBuildings::Of(BuildingTypeId(0))),
        open_links: Some(OpenLinks(LinkModeId(0))),
        open_pops: Some(OpenPops::Of(ProfessionId(0), false)),
        ..industries.clone()
    };
    let opened_place = Groups {
        open_buildings: Some(OpenBuildings::At(NodeId(0))),
        open_pops: Some(OpenPops::At(NodeId(0))),
        ..places.clone()
    };
    vec![
        (Screen::Companies, Groups::flat(), "Grant"),
        (Screen::Companies, industries, "Market share"),
        (Screen::Companies, opened.clone(), "Grant"),
        (Screen::Production, Groups::flat(), "Expand"),
        (Screen::Production, Groups::default(), "Output"),
        (Screen::Production, places.clone(), "Output"),
        (Screen::Production, opened.clone(), "Expand"),
        (Screen::Production, opened_place.clone(), "Expand"),
        (Screen::Logistics, Groups::flat(), "Upgrade"),
        (Screen::Logistics, Groups::default(), "Surcharge"),
        (Screen::Logistics, opened.clone(), "Upgrade"),
        (Screen::Population, Groups::flat(), "Share"),
        (Screen::Population, Groups::default(), "Living std"),
        (Screen::Population, places, "Living std"),
        (Screen::Population, opened, "Share"),
        (Screen::Population, opened_place, "Share"),
    ]
}

/// There are no companies with an industry on the first day, so this founds one of ours,
/// in place of the carriers.
fn with_a_company() -> Snapshot {
    let mut snapshot = EARTH_SNAPSHOT.clone();
    for carrier in snapshot.companies.iter_mut() {
        carrier.is_open = false;
    }
    let id = snapshot.companies.push(CompanyRow {
        country: EARTH_1836.scenario.player,
        home: NodeId(0),
        industry: Some(IndustryId(0)),
        is_open: true,
        main_good: Some(GoodId(0)),
        has_charter: false,
    });
    for (measure, value) in [
        (Measure::Sites(id), 12.0),
        (Measure::CompanyCash(id), 45_000.0),
        (Measure::CompanyProfit(id), 1_500.0),
        (Measure::CompanyTax(id), 100.0),
        (Measure::MarketShare(id, GoodId(0)), 1.0),
        (Measure::HeldBack(id, GoodId(0)), 0.5),
        (Measure::CharterFee(id), 125_000.0),
    ] {
        let terms = Vec::new();
        snapshot.figures.insert(measure, Figure { value, terms });
    }
    snapshot
}

#[test]
fn no_column_is_cut_off_in_the_window_that_the_app_opens() {
    let mut window = Window {
        defs: Arc::clone(&EARTH_1836),
        size: egui::vec2(1440.0, 900.0),
        ..Window::new(with_a_company(), ShellState::default())
    };
    use_theme(&window.ctx);
    for (screen, groups, last) in tables() {
        window.shell.docked = Some(screen);
        window.shell.groups = groups;
        for scope in [Scope::Ours, Scope::World] {
            window.shell.scope = scope;
            let drawn = window.settled();
            let name = format!("{screen:?} {scope:?}, {last}");
            let titles = drawn.texts.iter().filter(|it| it.text == screen.title());
            let title = titles.min_by(|a, b| a.center.y.total_cmp(&b.center.y));
            let title = title.expect("the screen is open");
            // The event log is as wide as the window, and has words of its own.
            let log = drawn
                .texts
                .iter()
                .find(|it| it.text.contains("Event Log ("));
            let below = log.expect("the log is open").center.y;
            let texts = drawn.texts.iter().filter(|text| {
                let center = text.center;
                center.x > title.x.min && (title.center.y..below).contains(&center.y)
            });
            let texts: Vec<_> = texts.collect();
            assert!(texts.iter().any(|text| text.text == last), "{name}");
            for text in texts {
                assert!(!text.is_cut_off, "{name}: {text:?}");
                assert!(!is_number(text) || !text.is_shortened, "{name}: {text:?}");
            }
        }
    }
}
