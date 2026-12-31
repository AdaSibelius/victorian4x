//! The order of groups on F2 and F4 to F6, and of the rows within them.

use defs::{Measure, PopId};

use super::{first_column_on, ledger, set, title_on};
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
