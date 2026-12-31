//! Every row of F2 and F4 to F6 is in one group, and F2 only groups the companies of the world.

use defs::Snapshot;

use super::{first_column_on, ledger};
use crate::facts::Facts;
use crate::shell::{BuildingsBy, CompaniesBy, Groups, PopsBy, Scope, Screen};
use crate::ui::tests::{CAMPAIGN, CHANNEL_1836};

/// A way to group a ledger, and what stands in the first column of its groups and of their rows.
struct Way {
    screen: Screen,
    groups: Groups,
    group: &'static str,
    row: &'static str,
    back: &'static str,
    /// The group and the name of every row in scope, from the snapshot alone.
    listed: fn(Facts<'_>, Scope) -> Vec<(String, String)>,
}

fn reaches_every_row(way: &Way) {
    let snapshot: &Snapshot = &CAMPAIGN;
    let facts = Facts {
        defs: &CHANNEL_1836,
        snapshot,
    };
    for scope in [Scope::Ours, Scope::World] {
        let mut listed = (way.listed)(facts, scope);
        assert!(!listed.is_empty(), "{:?} {scope:?}", way.screen);
        let mut window = ledger(snapshot.clone(), way.screen, way.groups.clone(), scope);
        let list = window.settled();
        let groups = first_column_on(&list, way.screen, way.group);
        let mut reached = Vec::new();
        for group in &groups {
            window.click_at(list.position(group));
            let opened = window.settled();
            let name = group.trim_start_matches("⏵ ");
            let rows = first_column_on(&opened, way.screen, way.row);
            reached.extend(rows.into_iter().map(|row| (name.to_owned(), row)));
            window.click_at(opened.position(way.back));
        }
        let again = first_column_on(&window.settled(), way.screen, way.group);
        assert_eq!(again, groups);
        listed.sort();
        reached.sort();
        assert_eq!(reached, listed, "{:?} {scope:?}", way.screen);
    }
}

fn is_in(facts: Facts<'_>, scope: Scope, node: defs::NodeId) -> bool {
    scope == Scope::World || facts.is_ours(node)
}

/// The profession or type, and the place, of every pop or building.
fn pops(facts: Facts<'_>, scope: Scope) -> Vec<(String, String)> {
    let pops = facts.snapshot.pops.ids();
    let pops = pops.filter(|id| is_in(facts, scope, facts.snapshot.pops[*id].node));
    let named = pops.map(|id| {
        let place = facts.node(facts.snapshot.pops[id].node).to_owned();
        (facts.profession(id).into_owned(), place)
    });
    named.collect()
}

fn buildings(facts: Facts<'_>, scope: Scope) -> Vec<(String, String)> {
    let rows = facts.snapshot.buildings.iter();
    let rows = rows.filter(|row| is_in(facts, scope, row.node));
    let named = rows.map(|row| {
        let building = facts.defs.buildings[row.building_type].name.clone();
        (building, facts.node(row.node).to_owned())
    });
    named.collect()
}

fn turned_around(rows: Vec<(String, String)>) -> Vec<(String, String)> {
    rows.into_iter().map(|(a, b)| (b, a)).collect()
}

#[test]
fn every_pop_can_be_reached_through_its_profession() {
    reaches_every_row(&Way {
        screen: Screen::Population,
        groups: Groups::default(),
        group: "Profession",
        row: "Place",
        back: "⏴ All professions",
        listed: pops,
    });
}

#[test]
fn every_pop_can_be_reached_through_its_place() {
    reaches_every_row(&Way {
        screen: Screen::Population,
        groups: Groups {
            pops_by: PopsBy::Place,
            ..Groups::default()
        },
        group: "Place",
        row: "Profession",
        back: "⏴ All places",
        listed: |facts, scope| turned_around(pops(facts, scope)),
    });
}

#[test]
fn every_building_can_be_reached_through_its_type() {
    reaches_every_row(&Way {
        screen: Screen::Production,
        groups: Groups::default(),
        group: "Type",
        row: "Place",
        back: "⏴ All types",
        listed: buildings,
    });
}

#[test]
fn every_building_can_be_reached_through_its_place() {
    reaches_every_row(&Way {
        screen: Screen::Production,
        groups: Groups {
            buildings_by: BuildingsBy::Place,
            ..Groups::default()
        },
        group: "Place",
        row: "Building",
        back: "⏴ All places",
        listed: |facts, scope| turned_around(buildings(facts, scope)),
    });
}

#[test]
fn every_link_can_be_reached_through_its_mode() {
    reaches_every_row(&Way {
        screen: Screen::Logistics,
        groups: Groups::default(),
        group: "Mode",
        row: "Link",
        back: "⏴ All modes",
        listed: |facts, scope| {
            let links = facts.defs.scenario.links.iter();
            // One end in our country makes a link ours too.
            let links =
                links.filter(|link| is_in(facts, scope, link.from) || is_in(facts, scope, link.to));
            let named = links.map(|link| {
                let ends = [link.from, link.to].map(|node| facts.node(node));
                let mode = facts.defs.link_modes[link.mode].name.clone();
                (mode, ends.join(" – "))
            });
            named.collect()
        },
    });
}

#[test]
fn every_company_can_be_reached_through_its_industry() {
    reaches_every_row(&Way {
        screen: Screen::Companies,
        groups: Groups {
            companies_by: CompaniesBy::Industry,
            ..Groups::default()
        },
        group: "Industry",
        row: "Company",
        back: "⏴ All industries",
        listed: |facts, scope| {
            let companies = &facts.snapshot.companies;
            let open = companies.ids().filter(|id| companies[*id].is_open);
            let open = open.filter(|id| scope == Scope::World || facts.is_our_company(*id));
            let named = open.map(|id| {
                let industry = facts.industry(companies[id].industry).to_owned();
                (industry, facts.company(id))
            });
            named.collect()
        },
    });
}

#[test]
fn f2_groups_the_companies_of_the_world_and_remembers_what_was_chosen_for_ours() {
    let groups = Groups::default();
    let mut window = ledger(CAMPAIGN.clone(), Screen::Companies, groups, Scope::Ours);
    let drawn = window.settled();
    assert!(drawn.shows("Carriers of Britain") && !drawn.shows("⏵ Freight"));

    window.click("World");
    let drawn = window.settled();
    assert!(drawn.shows("⏵ Freight") && !drawn.shows("Carriers of Prussia"));
    window.click("⏵ Freight");
    assert!(window.settled().shows("Carriers of Prussia"));

    // Ours are still listed flat, and the open group of the world waits for the way back.
    window.click("Own country");
    let drawn = window.settled();
    assert!(drawn.shows("Carriers of Britain") && !drawn.shows("⏴ All industries"));
    window.click("World");
    assert!(window.settled().shows("⏴ All industries"));

    window.click("Nothing");
    let drawn = window.settled();
    assert!(drawn.shows("Carriers of Britain") && drawn.shows("Carriers of Prussia"));
    window.click("Own country");
    let switch = super::super::ledgers::pane(&window.settled(), Screen::Companies);
    let switch = switch.iter().filter(|text| text.text == "Industry");
    let switch = switch.min_by(|a, b| a.center.y.total_cmp(&b.center.y));
    window.click_at(switch.expect("the switch").center);
    let drawn = window.settled();
    assert!(drawn.shows("⏵ Freight") && drawn.shows("Most profitable"));
}

#[test]
fn a_place_abroad_gives_way_to_the_list_of_groups_when_only_ours_are_listed() {
    let by_place = Groups {
        buildings_by: BuildingsBy::Place,
        pops_by: PopsBy::Place,
        ..Groups::default()
    };
    for screen in [Screen::Production, Screen::Population] {
        let mut window = ledger(CAMPAIGN.clone(), screen, by_place.clone(), Scope::World);
        window.click("⏵ Paris");
        assert!(window.settled().shows("⏴ All places"), "{screen:?}");
        window.click("Own country");
        let drawn = window.settled();
        assert!(drawn.shows("⏵ London"), "{screen:?}");
        assert!(!drawn.shows("⏵ Paris") && !drawn.shows("⏴ All places"));
    }
}
