//! The order of groups on F2 and F4 to F6, and of the rows within them.

use defs::{BuildingId, CompanyId, IndustryId, LinkId, Measure, PopId, Snapshot};

use super::{first_column_on, ledger, set, title_on};
use crate::facts::Facts;
use crate::shell::{BuildingsBy, Groups, PopsBy, Scope, Screen};
use crate::ui::tests::{Window, CAMPAIGN, CHANNEL_1836};

fn sort_by(window: &mut Window, screen: Screen, name: &str) {
    let title = title_on(&window.settled(), screen, name);
    window.click_at(title);
}

/// They are defined in another order, and as words, "10,000 in …" would come after "9,000 in …".
#[test]
fn professions_are_ordered_by_how_many_they_are_and_by_how_many_go_hungry() {
    let mut snapshot = CAMPAIGN.clone();
    let pops: Vec<PopId> = snapshot.pops.ids().collect();
    let first = |name: &str| {
        let is_it = |id: &&PopId| {
            let profession = CAMPAIGN.pops[**id].profession;
            CHANNEL_1836.professions[profession].name == name
        };
        *pops.iter().find(is_it).expect(name)
    };
    let [laborers, farmers, artisans] = ["Laborers", "Farmers", "Artisans"].map(first);
    for id in &pops {
        set(&mut snapshot, Measure::PopSize(*id), 0.0);
        set(&mut snapshot, Measure::StandardOfLiving(*id), 10.0);
    }
    set(&mut snapshot, Measure::PopSize(laborers), 9_000.0);
    set(&mut snapshot, Measure::PopSize(farmers), 10_000.0);
    set(&mut snapshot, Measure::PopSize(artisans), 100.0);
    // Below 5 points, people go hungry.
    set(&mut snapshot, Measure::StandardOfLiving(artisans), 4.9);
    let screen = Screen::Population;
    let mut window = ledger(snapshot, screen, Groups::default(), Scope::World);
    sort_by(&mut window, screen, "People");
    let names = first_column_on(&window.settled(), screen, "Profession");
    assert_eq!(names[..2], ["⏵ Farmers", "⏵ Laborers"]);
    sort_by(&mut window, screen, "Hungry");
    let names = first_column_on(&window.settled(), screen, "Profession");
    assert_eq!(names[0], "⏵ Artisans");
}

#[test]
fn an_order_within_one_place_holds_for_the_next_place_too() {
    let mut snapshot = CAMPAIGN.clone();
    let measures: Vec<Measure> = snapshot.figures.keys().copied().collect();
    for measure in measures {
        if let Measure::Wealth(_) | Measure::Workers(_) = measure {
            set(&mut snapshot, measure, 1.0);
        }
    }
    let nodes: Vec<_> = snapshot.owners.ids().collect();
    let name = |node| CHANNEL_1836.scenario.nodes[node].name.clone();
    // The last of each place is the richest, and the last building has the most workers.
    let mut last_ones = Vec::new();
    for node in &nodes[..2] {
        let pop = snapshot
            .pops
            .ids()
            .filter(|id| CAMPAIGN.pops[*id].node == *node);
        let pop = pop.last().expect("people live there");
        let building = snapshot.buildings.ids();
        let building = building.filter(|id| CAMPAIGN.buildings[*id].node == *node);
        let building = building.last().expect("it has buildings");
        set(&mut snapshot, Measure::Wealth(pop), 50.0);
        set(&mut snapshot, Measure::Workers(building), 50.0);
        last_ones.push((name(*node), pop, building));
    }
    let groups = Groups {
        buildings_by: BuildingsBy::Place,
        pops_by: PopsBy::Place,
        ..Groups::default()
    };
    for (screen, column, row) in [
        (Screen::Population, "Savings", "Profession"),
        (Screen::Production, "Workers", "Building"),
    ] {
        let mut window = ledger(snapshot.clone(), screen, groups.clone(), Scope::World);
        for (index, (place, pop, building)) in last_ones.iter().enumerate() {
            window.click(&format!("⏵ {place}"));
            if index == 0 {
                sort_by(&mut window, screen, column);
            }
            let first = first_column_on(&window.settled(), screen, row)[0].clone();
            let facts = window.facts();
            let expected = match screen {
                Screen::Population => facts.profession(*pop).into_owned(),
                _ => facts.building_type(*building).to_owned(),
            };
            assert_eq!(first, expected, "{place}");
            window.click("⏴ All places");
        }
    }
}

/// Names of the groups before and after a click on a title.
fn groups_by(snapshot: Snapshot, screen: Screen, first: &str, sorted: &str) -> [Vec<String>; 2] {
    let mut window = ledger(snapshot, screen, Groups::default(), Scope::World);
    let before = first_column_on(&window.settled(), screen, first);
    sort_by(&mut window, screen, sorted);
    [before, first_column_on(&window.settled(), screen, first)]
}

/// The largest group, and a smaller one that comes after it and has two rows or more.
fn large_and_small<I: Copy>(ids: &[I], name: impl Fn(I) -> String) -> [(String, Vec<I>); 2] {
    let mut groups: Vec<(String, Vec<I>)> = Vec::new();
    for id in ids {
        let name = name(*id);
        match groups.iter_mut().find(|group| group.0 == name) {
            Some(group) => group.1.push(*id),
            None => groups.push((name, vec![*id])),
        }
    }
    groups.sort_by_key(|group| group.1.len());
    let large = groups.pop().expect("there are groups");
    let small = groups.into_iter().find(|group| group.1.len() > 1);
    [large, small.expect("another group has two rows")]
}

#[test]
fn types_are_ordered_by_how_many_are_idle_and_not_by_how_many_there_are() {
    let mut snapshot = CAMPAIGN.clone();
    let facts = Facts {
        defs: &CHANNEL_1836,
        snapshot: &CAMPAIGN,
    };
    let ids: Vec<BuildingId> = CAMPAIGN.buildings.ids().collect();
    let [large, small] = large_and_small(&ids, |id| facts.building_type(id).to_owned());
    for id in &ids {
        set(&mut snapshot, Measure::Workers(*id), 100.0);
    }
    for id in [large.1[0], small.1[0], small.1[1]] {
        set(&mut snapshot, Measure::Workers(id), 0.0);
    }
    let [before, after] = groups_by(snapshot, Screen::Production, "Type", "Idle");
    let expected = [small.0, large.0].map(|name| format!("⏵ {name}"));
    assert_ne!(before[..2], expected);
    assert_eq!(after[..2], expected);
}

#[test]
fn modes_are_ordered_by_how_many_links_are_crowded_and_not_by_how_many_there_are() {
    let mut snapshot = CAMPAIGN.clone();
    let facts = Facts {
        defs: &CHANNEL_1836,
        snapshot: &CAMPAIGN,
    };
    let ids: Vec<LinkId> = CHANNEL_1836.scenario.links.ids().collect();
    let [large, small] = large_and_small(&ids, |id| facts.link_mode(id).to_owned());
    for id in &ids {
        set(&mut snapshot, Measure::CongestionSurcharge(*id), 0.0);
    }
    for id in [large.1[0], small.1[0], small.1[1]] {
        set(&mut snapshot, Measure::CongestionSurcharge(id), 0.5);
    }
    let [before, after] = groups_by(snapshot, Screen::Logistics, "Mode", "Crowded");
    let expected = [small.0, large.0].map(|name| format!("⏵ {name}"));
    assert_ne!(before[..2], expected);
    assert_eq!(after[..2], expected);
}

/// As words, "2 companies" would come before "10 companies".
#[test]
fn industries_are_ordered_by_how_many_companies_they_have() {
    let mut snapshot = CAMPAIGN.clone();
    for company in snapshot.companies.iter_mut() {
        company.is_open = false;
    }
    let carrier = CAMPAIGN.companies[CompanyId(0)];
    for (industry, companies) in [
        (None, 2),
        (Some(IndustryId(0)), 1),
        (Some(IndustryId(1)), 10),
    ] {
        for _ in 0..companies {
            let mut company = carrier;
            (company.industry, company.is_open) = (industry, true);
            snapshot.companies.push(company);
        }
    }
    let [before, after] = groups_by(snapshot, Screen::Companies, "Industry", "Companies");
    let name = |id| {
        format!(
            "⏵ {}",
            CHANNEL_1836.companies.industries[IndustryId(id)].name
        )
    };
    let freight = "⏵ Freight".to_owned();
    assert_eq!(before, [freight.clone(), name(0), name(1)]);
    assert_eq!(after, [name(1), freight, name(0)]);
}

#[test]
fn links_and_companies_are_ordered_within_their_group() {
    let mut snapshot = CAMPAIGN.clone();
    let facts = Facts {
        defs: &CHANNEL_1836,
        snapshot: &CAMPAIGN,
    };
    let links = CHANNEL_1836.scenario.links.ids();
    let sea: Vec<LinkId> = links
        .filter(|id| facts.link_mode(*id) == "Sea Lane")
        .collect();
    for (index, id) in sea.iter().enumerate() {
        set(&mut snapshot, Measure::LinkLoad(*id), 0.01 * index as f64);
    }
    let companies = CAMPAIGN.companies.ids();
    let carriers: Vec<CompanyId> = companies
        .filter(|id| CAMPAIGN.companies[*id].industry.is_none())
        .collect();
    for (index, id) in carriers.iter().enumerate() {
        set(&mut snapshot, Measure::CompanyCash(*id), index as f64);
    }
    let links = sea.iter().rev().map(|id| facts.link_ends(*id)).collect();
    let companies = carriers.iter().rev().map(|id| facts.company(*id));
    let companies = companies.collect();
    let lists: [(_, _, _, _, Vec<String>); 2] = [
        (Screen::Logistics, "⏵ Sea Lane", "Load", "Link", links),
        (Screen::Companies, "⏵ Freight", "Cash", "Company", companies),
    ];
    for (screen, group, column, name, expected) in lists {
        let mut window = ledger(snapshot.clone(), screen, Groups::default(), Scope::World);
        window.click(group);
        sort_by(&mut window, screen, column);
        assert!(expected.len() > 1);
        assert_eq!(first_column_on(&window.settled(), screen, name), expected);
    }
}
