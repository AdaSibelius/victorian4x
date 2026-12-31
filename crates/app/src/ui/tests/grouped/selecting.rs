//! What is selected stands out in its group, and in the list of groups, on F2 and F4 to F6.

use defs::{NodeId, Snapshot};

use super::ledger;
use crate::selection::Subject;
use crate::shell::{
    BuildingsBy, CompaniesBy, Groups, OpenBuildings, OpenCompanies, OpenLinks, OpenPops, PopsBy,
    Scope, Screen,
};
use crate::ui::tests::{Window, CAMPAIGN, CHANNEL_1836};

/// One subject of each ledger at a place.
struct Chosen {
    screen: Screen,
    subject: Subject,
    /// With its group opened, and the columns of its row there.
    opened: Groups,
    columns: usize,
}

fn at(node: NodeId) -> [Chosen; 4] {
    let snapshot: &Snapshot = &CAMPAIGN;
    let pop = snapshot
        .pops
        .ids()
        .find(|id| snapshot.pops[*id].node == node);
    let pop = pop.expect("people live there");
    let building = snapshot.buildings.ids();
    let building = { building }.find(|id| snapshot.buildings[*id].node == node);
    let building = building.expect("it has a building");
    let links = &CHANNEL_1836.scenario.links;
    let link = links
        .ids()
        .find(|id| links[*id].from == node && !is_ours(links[*id].to, node));
    let link = link.expect("a link starts there");
    let companies = &snapshot.companies;
    let country = snapshot.owners[node];
    let is_there =
        |id: &defs::CompanyId| companies[*id].is_open && companies[*id].country == country;
    let company = companies.ids().find(is_there).expect("its carriers");
    let (row, groups) = (snapshot.pops[pop], Groups::default);
    [
        Chosen {
            screen: Screen::Population,
            subject: Subject::Pop(pop),
            opened: Groups {
                open_pops: Some(OpenPops::Of(row.profession, row.enslaved)),
                ..groups()
            },
            columns: 8,
        },
        Chosen {
            screen: Screen::Production,
            subject: Subject::Building(building),
            opened: Groups {
                open_buildings: Some(OpenBuildings::Of(
                    snapshot.buildings[building].building_type,
                )),
                ..groups()
            },
            columns: 8,
        },
        Chosen {
            screen: Screen::Logistics,
            subject: Subject::Link(link),
            opened: Groups {
                open_links: Some(OpenLinks(links[link].mode)),
                ..groups()
            },
            columns: 11,
        },
        Chosen {
            screen: Screen::Companies,
            subject: Subject::Company(company),
            opened: Groups {
                companies_by: CompaniesBy::Industry,
                open_companies: Some(OpenCompanies(companies[company].industry)),
                ..groups()
            },
            columns: 8,
        },
    ]
}

/// Whether `node` is ours while `other` is not. A link with one end of ours is one of ours.
fn is_ours(node: NodeId, other: NodeId) -> bool {
    let player = CHANNEL_1836.scenario.player;
    CAMPAIGN.owners[node] == player && CAMPAIGN.owners[other] != player
}

fn place(name: &str) -> NodeId {
    let nodes = &CHANNEL_1836.scenario.nodes;
    let found = nodes.ids().find(|id| nodes[*id].name == name);
    found.expect(name)
}

/// How many cells stand out for `subject`.
fn marked(window: &mut Window, subject: Subject) -> usize {
    let fill = window.ctx.style().visuals.selection.bg_fill;
    window.shell.selection = None;
    let before = window.settled().count_fill(fill);
    window.shell.selection = Some(subject.into());
    window.settled().count_fill(fill) - before
}

#[test]
fn the_group_of_what_is_selected_stands_out_only_where_it_is_listed() {
    let (ours, abroad) = (at(place("London")), at(place("Paris")));
    for (own, foreign) in ours.iter().zip(&abroad) {
        let screen = own.screen;
        let groups = Groups {
            companies_by: CompaniesBy::Industry,
            ..Groups::default()
        };
        // A row of a group has a cell for each column.
        let columns = if screen == Screen::Companies { 6 } else { 7 };
        let mut window = ledger(CAMPAIGN.clone(), screen, groups, Scope::Ours);
        assert_eq!(marked(&mut window, own.subject), columns, "{screen:?}");
        assert_eq!(marked(&mut window, foreign.subject), 0, "{screen:?}");
        window.shell.scope = Scope::World;
        assert_eq!(marked(&mut window, foreign.subject), columns, "{screen:?}");
    }
}

#[test]
fn a_selected_row_stands_out_in_its_opened_group() {
    for own in at(place("London")) {
        let mut window = ledger(CAMPAIGN.clone(), own.screen, own.opened, Scope::Ours);
        let marked = marked(&mut window, own.subject);
        assert_eq!(marked, own.columns, "{:?}", own.screen);
    }
}

/// Every place has people of all professions and buildings of many types, so it marks none.
#[test]
fn a_selected_place_stands_out_among_places_only() {
    let london = Subject::Node(place("London"));
    let by_place = Groups {
        buildings_by: BuildingsBy::Place,
        pops_by: PopsBy::Place,
        ..Groups::default()
    };
    for screen in [Screen::Population, Screen::Production] {
        let mut places = ledger(CAMPAIGN.clone(), screen, by_place.clone(), Scope::Ours);
        assert_eq!(marked(&mut places, london), 7, "{screen:?}");
        let pop_there = at(place("London"))
            .into_iter()
            .find(|it| it.screen == screen);
        let pop_there = pop_there.expect("it is one of the four").subject;
        assert_eq!(marked(&mut places, pop_there), 7, "{screen:?}");
        let mut others = ledger(CAMPAIGN.clone(), screen, Groups::default(), Scope::Ours);
        assert_eq!(marked(&mut others, london), 0, "{screen:?}");
    }
}

#[test]
fn a_click_on_what_a_group_names_selects_it() {
    let groups = Groups::default();
    let mut window = ledger(CAMPAIGN.clone(), Screen::Logistics, groups, Scope::Ours);
    let sea = super::row_on(&window.settled(), Screen::Logistics, "⏵ Sea Lane");
    window.click(&sea[2]);
    let chosen = window.shell.selection.map(|chosen| chosen.subject);
    let Some(Subject::Link(link)) = chosen else {
        panic!("{:?} is a link, not {chosen:?}", sea[2]);
    };
    assert_eq!(window.facts().link_ends(link), sea[2]);
    assert_eq!(window.facts().link_mode(link), "Sea Lane");
}
