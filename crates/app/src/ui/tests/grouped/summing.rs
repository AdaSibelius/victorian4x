//! What the row of a group says on F2 and F4 to F6, with figures that are set by hand.

use defs::{BuildingId, CompanyId, LinkId, Measure, NodeId, PopId, Snapshot};

use super::{ledger, row_on, set, LONDON};
use crate::facts::Facts;
use crate::shell::{BuildingsBy, Groups, PopsBy, Scope, Screen};
use crate::ui::tests::{CAMPAIGN, CHANNEL_1836};

fn facts(snapshot: &Snapshot) -> Facts<'_> {
    Facts {
        defs: &CHANNEL_1836,
        snapshot,
    }
}

fn our_nodes() -> Vec<NodeId> {
    facts(&CAMPAIGN).our_nodes().collect()
}

fn pop_of(name: &str, node: NodeId) -> PopId {
    let mut pops = CAMPAIGN.pops.ids();
    let is_it = |id: &PopId| facts(&CAMPAIGN).profession(*id) == name;
    let found = pops.find(|id| CAMPAIGN.pops[*id].node == node && is_it(id));
    found.expect(name)
}

/// Everyone gone but 1,000 laborers in each of our places, who live well.
fn laborers_only() -> Snapshot {
    let mut snapshot = CAMPAIGN.clone();
    for id in CAMPAIGN.pops.ids() {
        set(&mut snapshot, Measure::PopSize(id), 0.0);
        set(&mut snapshot, Measure::StandardOfLiving(id), 0.0);
    }
    for node in our_nodes() {
        let id = pop_of("Laborers", node);
        set(&mut snapshot, Measure::PopSize(id), 1_000.0);
        set(&mut snapshot, Measure::StandardOfLiving(id), 10.0);
    }
    snapshot
}

#[test]
fn a_profession_says_how_many_go_hungry_and_where_it_lives_worst_and_best() {
    let (mut snapshot, ours) = (laborers_only(), our_nodes());
    // Below 5 points, people go hungry. At 5, they do not.
    for (node, points) in [(ours[0], 4.9), (ours[1], 5.0), (ours[2], 12.0)] {
        let id = pop_of("Laborers", node);
        set(&mut snapshot, Measure::StandardOfLiving(id), points);
    }
    for node in &ours {
        set(
            &mut snapshot,
            Measure::StandardOfLiving(pop_of("Farmers", *node)),
            8.0,
        );
    }
    // Nobody is left here, so it is no example of how laborers live.
    let left = pop_of("Laborers", ours[3]);
    set(&mut snapshot, Measure::PopSize(left), 0.0);
    set(&mut snapshot, Measure::StandardOfLiving(left), 0.0);
    let people = 1_000 * (ours.len() - 1);
    let share = 100.0 * 1_000.0 / people as f64;
    let name = |node| facts(&CAMPAIGN).node(node).to_owned();
    let thousands = people / 1_000;
    let expected = [
        "⏵ Laborers".to_owned(),
        format!("{thousands},000 in {} places", ours.len()),
        format!("1,000 ({share:.0}%)"),
        name(ours[0]),
        "4.9".to_owned(),
        name(ours[2]),
        "12.0".to_owned(),
    ];
    let screen = Screen::Population;
    let mut window = ledger(snapshot, screen, Groups::default(), Scope::Ours);
    let drawn = window.settled();
    assert_eq!(row_on(&drawn, screen, "⏵ Laborers"), expected);
    // Of a profession without anyone, nobody goes hungry.
    let farmers = row_on(&drawn, screen, "⏵ Farmers");
    let nobody = format!("0 in {} places", ours.len());
    assert_eq!(farmers[1..3], [nobody, "0 (0%)".to_owned()]);

    window.click("⏵ Laborers");
    let note = format!("{}, hungry {}", expected[1], expected[2]);
    assert!(window.settled().shows(&note), "{note}");
}

#[test]
fn a_place_names_the_professions_that_live_worst_and_best() {
    let mut snapshot = laborers_only();
    let clerks = pop_of("Clerks", LONDON);
    set(&mut snapshot, Measure::PopSize(clerks), 250.0);
    set(&mut snapshot, Measure::StandardOfLiving(clerks), 3.0);
    let screen = Screen::Population;
    let groups = Groups {
        pops_by: PopsBy::Place,
        ..Groups::default()
    };
    let mut window = ledger(snapshot, screen, groups, Scope::Ours);
    let there = CAMPAIGN.pops.iter().filter(|row| row.node == LONDON);
    let people = format!("1,250 in {} professions", there.count());
    let texts = row_on(&window.settled(), screen, "⏵ London");
    // 250 of 1,250 people.
    let expected = [
        "⏵ London",
        &people,
        "250 (20%)",
        "Clerks",
        "3.0",
        "Laborers",
        "10.0",
    ];
    assert_eq!(texts, expected);
}

#[test]
fn enslaved_people_have_a_group_of_their_own() {
    let mut snapshot = CAMPAIGN.clone();
    let laborers = pop_of("Laborers", LONDON);
    snapshot.pops[laborers].enslaved = true;
    set(&mut snapshot, Measure::PopSize(laborers), 77.0);
    let screen = Screen::Population;
    let mut window = ledger(snapshot, screen, Groups::default(), Scope::Ours);
    let drawn = window.settled();
    assert_eq!(
        row_on(&drawn, screen, "⏵ Enslaved laborers")[1],
        "77 in 1 place"
    );
    let others = format!("in {} places", our_nodes().len() - 1);
    assert!(row_on(&drawn, screen, "⏵ Laborers")[1].ends_with(&others));
}

#[test]
fn a_type_and_a_place_say_how_many_buildings_are_idle_and_name_the_largest_employer() {
    let mut snapshot = CAMPAIGN.clone();
    let buildings = &CAMPAIGN.buildings;
    let ours = |id: &BuildingId| facts(&CAMPAIGN).is_ours(buildings[*id].node);
    let ours: Vec<BuildingId> = buildings.ids().filter(ours).collect();
    for id in &ours {
        set(&mut snapshot, Measure::Workers(*id), 0.0);
    }
    let farms = |id: &&BuildingId| facts(&CAMPAIGN).building_type(**id) == "Grain Farm";
    let farms: Vec<BuildingId> = ours.iter().filter(farms).copied().collect();
    set(&mut snapshot, Measure::Workers(farms[0]), 20.0);
    set(&mut snapshot, Measure::Workers(farms[1]), 300.0);
    set(&mut snapshot, Measure::BuildingLevel(farms[1]), 7.0);
    let grain = CHANNEL_1836.methods[buildings[farms[1]].method].outputs[0].good;
    set(&mut snapshot, Measure::Output(farms[1], grain), 42.0);
    let idle = |some: usize, of: usize| format!("{some} of {of} buildings");

    let screen = Screen::Production;
    let mut window = ledger(snapshot.clone(), screen, Groups::default(), Scope::Ours);
    let node = buildings[farms[1]].node;
    let expected = [
        "⏵ Grain Farm",
        &idle(farms.len() - 2, farms.len()),
        facts(&CAMPAIGN).node(node),
        "300",
        "7",
        facts(&CAMPAIGN).good(grain),
        "42.0",
    ];
    assert_eq!(row_on(&window.settled(), screen, "⏵ Grain Farm"), expected);

    window.shell.groups.buildings_by = BuildingsBy::Place;
    let place = format!("⏵ {}", facts(&CAMPAIGN).node(node));
    let there = ours.iter().filter(|id| buildings[**id].node == node);
    let texts = row_on(&window.settled(), screen, &place);
    assert_eq!(texts[1], idle(there.clone().count() - 1, there.count()));
    assert_eq!(texts[2..4], ["Grain Farm", "300"]);

    // The first alert about idle buildings comes with the first market, and so does this.
    let mut earlier = snapshot;
    earlier.days_elapsed = 6;
    let groups = Groups {
        buildings_by: BuildingsBy::Place,
        ..Groups::default()
    };
    let mut window = ledger(earlier, screen, groups, Scope::Ours);
    let texts = row_on(&window.settled(), screen, &place);
    let there = ours.iter().filter(|id| buildings[**id].node == node);
    assert_eq!(texts[1], idle(0, there.count()));
}

#[test]
fn a_mode_says_how_many_links_are_crowded_and_names_the_fullest() {
    let mut snapshot = CAMPAIGN.clone();
    let links = &CHANNEL_1836.scenario.links;
    let is_sea = |id: &LinkId| facts(&CAMPAIGN).link_mode(*id) == "Sea Lane";
    let sea: Vec<LinkId> = links.ids().filter(is_sea).collect();
    for id in &sea {
        set(&mut snapshot, Measure::LinkLoad(*id), 0.1);
        set(&mut snapshot, Measure::CongestionSurcharge(*id), 0.0);
    }
    for (id, load, surcharge) in [(sea[1], 0.95, 0.4), (sea[2], 0.97, 0.7)] {
        set(&mut snapshot, Measure::LinkLoad(id), load);
        set(&mut snapshot, Measure::CongestionSurcharge(id), surcharge);
    }
    set(&mut snapshot, Measure::LinkCapacity(sea[2]), 4_000.0);
    set(&mut snapshot, Measure::FreightCost(sea[2]), 2.5);
    let screen = Screen::Logistics;
    let mut window = ledger(snapshot, screen, Groups::default(), Scope::World);
    let crowded = format!("2 of {} links", sea.len());
    let expected = [
        "⏵ Sea Lane",
        &crowded,
        &facts(&CAMPAIGN).link_ends(sea[2]),
        "97.0%",
        "4,000.0",
        "£2.50",
        "£0.70",
    ];
    assert_eq!(row_on(&window.settled(), screen, "⏵ Sea Lane"), expected);
    window.click("⏵ Sea Lane");
    assert!(window.settled().shows(&format!("Crowded {crowded}")));
}

#[test]
fn an_industry_names_its_most_profitable_company() {
    let mut snapshot = CAMPAIGN.clone();
    let companies = &CAMPAIGN.companies;
    let is_carrier = |id: &CompanyId| companies[*id].is_open && companies[*id].industry.is_none();
    let carriers: Vec<CompanyId> = companies.ids().filter(is_carrier).collect();
    for id in &carriers {
        set(&mut snapshot, Measure::CompanyProfit(*id), -5.0);
    }
    let best = carriers[1];
    set(&mut snapshot, Measure::CompanyProfit(best), 120.0);
    set(&mut snapshot, Measure::CompanyCash(best), 3_400.0);
    set(&mut snapshot, Measure::Sites(best), 9.0);
    let screen = Screen::Companies;
    let mut window = ledger(snapshot, screen, Groups::default(), Scope::World);
    let count = carriers.len();
    // Each country has carriers of its own. They have no market, so the last column is empty.
    let expected = [
        "⏵ Freight",
        &format!("{count} companies in {count} countries"),
        &facts(&CAMPAIGN).company(best),
        "£120",
        "£3,400",
        "9",
    ];
    assert_eq!(row_on(&window.settled(), screen, "⏵ Freight"), expected);
}

/// Some figures are missing, and those of other kinds come before and after.
#[test]
fn figures_read_in_one_go_are_those_that_are_looked_up() {
    let mut snapshot = CAMPAIGN.clone();
    let count = snapshot.pops.len();
    for gone in [0, 3, 4, count as u32 - 1] {
        let gone = snapshot.figures.remove(&Measure::PopSize(PopId(gone)));
        assert!(gone.is_some());
    }
    let facts = facts(&snapshot);
    let values = facts.values_of(count, Measure::PopSize);
    assert_eq!(values.len(), count);
    for id in snapshot.pops.ids() {
        assert_eq!(values[id], facts.value(Measure::PopSize(id)), "{id:?}");
    }
    assert!(facts.values_of(0, Measure::PopSize).is_empty());
}
