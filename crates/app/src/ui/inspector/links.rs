//! What else a subject is connected to, such as who uses or supplies it.

use defs::{BuildingId, Cause, GoodId, IgId, Measure, NodeId, PopId, TechId};

use super::{company_links, diplomatic_links};
use crate::facts::drafts::Draft;
use crate::facts::Facts;
use crate::selection::Subject;
use crate::ui::view::View;

/// A subject, and the number that says how much it matters here.
pub(super) type Row = (Subject, Option<Measure>);

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>, subject: Subject) {
    for (title, rows) in groups(view.facts, subject) {
        if rows.is_empty() {
            continue;
        }
        ui.add_space(6.0);
        ui.strong(title);
        for (subject, measure) in rows {
            let name = view.facts.subject(subject);
            // The value first: the name takes what is left, and both need the view.
            let height = ui.spacing().interact_size.y;
            let layout = egui::Layout::right_to_left(egui::Align::Center);
            ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), height), layout, |ui| {
                if let Some(measure) = measure {
                    view.number(ui, measure);
                }
                let layout = egui::Layout::left_to_right(egui::Align::Center);
                ui.with_layout(layout, |ui| view.name(ui, name, subject));
            });
        }
    }
}

pub fn groups(facts: Facts<'_>, subject: Subject) -> Vec<(&'static str, Vec<Row>)> {
    match subject {
        Subject::Country(id) => diplomatic_links::country(facts, id),
        Subject::Company(id) => company_links::company(facts, id),
        Subject::Treaty(id) => diplomatic_links::treaty(facts, id),
        Subject::War(id) => diplomatic_links::war(facts, id),
        Subject::Front(id) => diplomatic_links::front(facts, id),
        Subject::Draft(Draft::Demands(draft)) => {
            vec![("See also", plain([Subject::Country(draft.target)]))]
        }
        Subject::Draft(Draft::Deal(draft)) => {
            vec![("See also", plain([Subject::War(draft.war)]))]
        }
        Subject::Node(id) => node(facts, id),
        Subject::Market(node, good) => {
            let mut groups = vec![("Supplied by", suppliers(facts, node, good))];
            groups.extend(buyers(facts, good, Some(node)));
            groups.push((
                "See also",
                plain([Subject::Good(good), Subject::Node(node)]),
            ));
            groups
        }
        Subject::Good(good) => {
            let snapshot = facts.snapshot;
            let nodes = snapshot.owners.ids();
            let markets = nodes.map(|node| {
                let price = Measure::Price(node, good);
                (Subject::Market(node, good), Some(price))
            });
            let makers = snapshot.buildings.ids().filter(|id| {
                let method = &facts.defs.methods[snapshot.buildings[*id].method];
                method.outputs.iter().any(|made| made.good == good)
            });
            let makers = makers.map(|id| (Subject::Building(id), Some(Measure::Output(id, good))));
            let mut groups = vec![
                ("Prices", markets.collect()),
                ("Made by, output", makers.collect()),
            ];
            groups.extend(buyers(facts, good, None));
            groups
        }
        Subject::Building(id) => building(facts, id),
        Subject::Project(id) => {
            if let Some(row) = facts.project(id) {
                let goods = facts.construction_cost(row.work).iter().map(|cost| {
                    let stock = Measure::Stock(row.node, cost.good);
                    (Subject::Market(row.node, cost.good), Some(stock))
                });
                return vec![
                    ("Needs goods, in stock", goods.collect()),
                    ("See also", plain([Subject::Node(row.node)])),
                ];
            }
            if let Some(order) = facts.yard_order(id) {
                let parts = &facts.snapshot.designs[order.design].parts;
                let goods = facts
                    .defs
                    .goods
                    .ids()
                    .filter(|good| {
                        sim::explain_design(facts.defs, parts, defs::DesignStat::Cost(*good), None)
                            > 0.0
                    })
                    .map(|good| {
                        (
                            Subject::Market(order.node, good),
                            Some(Measure::Stock(order.node, good)),
                        )
                    });
                return vec![
                    ("Needs goods, in stock", goods.collect()),
                    (
                        "See also",
                        plain([
                            Subject::Design(order.design),
                            Subject::Building(order.building),
                            Subject::Node(order.node),
                        ]),
                    ),
                ];
            }
            Vec::new()
        }
        Subject::Link(id) => {
            let def = &facts.defs.scenario.links[id];
            let ends = plain([Subject::Node(def.from), Subject::Node(def.to)]);
            vec![("Connects", ends), company_links::carriers_of(facts, id)]
        }
        Subject::Pop(id) => pop(facts, id),
        Subject::InterestGroup(id) => vec![("Followers", followers(facts, id))],
        Subject::Tech(id) => tech(facts, id),
        Subject::Design(id) => {
            let Some(row) = facts.snapshot.designs.get(id) else {
                return Vec::new();
            };
            let forces = facts
                .snapshot
                .formations
                .ids()
                .filter(|fid| facts.snapshot.formations[*fid].design == id)
                .map(|fid| (Subject::Formation(fid), Some(Measure::Readiness(fid))));
            vec![
                ("Country", plain([Subject::Country(row.country)])),
                ("Active formations", forces.collect()),
            ]
        }
        Subject::Formation(id) => {
            let Some(row) = facts.snapshot.formations.get(id) else {
                return Vec::new();
            };
            let mut places = vec![Subject::Node(row.node)];
            if let Some(voyage) = row.voyage {
                places.push(Subject::Node(voyage.to));
            }
            vec![
                ("Design", plain([Subject::Design(row.design)])),
                ("Location / destination", plain(places)),
                ("Country", plain([Subject::Country(row.country)])),
            ]
        }
        Subject::DraftStat(..) => Vec::new(),
    }
}

pub(super) fn plain(subjects: impl IntoIterator<Item = Subject>) -> Vec<Row> {
    subjects
        .into_iter()
        .map(|subject| (subject, None))
        .collect()
}

fn node(facts: Facts<'_>, id: NodeId) -> Vec<(&'static str, Vec<Row>)> {
    let snapshot = facts.snapshot;
    let owner = snapshot.owners[id].map(Subject::Country);
    let markets = facts.defs.goods.ids().map(|good| {
        let price = Measure::Price(id, good);
        (Subject::Market(id, good), Some(price))
    });
    let buildings = snapshot.buildings.ids();
    let buildings = buildings.filter(|building| snapshot.buildings[*building].node == id);
    let buildings = buildings.map(|building| {
        let level = Measure::BuildingLevel(building);
        (Subject::Building(building), Some(level))
    });
    let pops = facts.inhabited_pops();
    let pops = pops.filter(|pop| snapshot.pops[*pop].node == id);
    let pops = pops.map(|pop| (Subject::Pop(pop), Some(Measure::PopSize(pop))));
    let links = snapshot.links.ids().filter(|link| {
        let def = &facts.defs.scenario.links[*link];
        def.from == id || def.to == id
    });
    let links = links.map(|link| (Subject::Link(link), Some(Measure::LinkLoad(link))));
    let projects = snapshot.projects.iter().filter(|row| row.node == id);
    let projects = projects.map(|row| (Subject::Project(row.id), Some(Measure::Progress(row.id))));
    vec![
        ("Country", plain(owner)),
        ("Under construction", projects.collect()),
        ("Buildings, level", buildings.collect()),
        ("People", pops.collect()),
        ("Prices", markets.collect()),
        ("Links, load", links.collect()),
    ]
}

/// Whose goods were for sale at the last market, wherever they were made.
fn suppliers(facts: Facts<'_>, node: NodeId, good: GoodId) -> Vec<Row> {
    let supply = facts.figure(Measure::Supply(node, good));
    let terms = supply.into_iter().flat_map(|figure| &figure.terms);
    let makers = terms.filter_map(|term| match term.cause {
        Cause::Building(id) => Some(Subject::Building(id)),
        _ => None,
    });
    plain(makers)
}

/// Who uses up a good, and who needs it: at one node, or everywhere.
fn buyers(facts: Facts<'_>, good: GoodId, at: Option<NodeId>) -> Vec<(&'static str, Vec<Row>)> {
    let snapshot = facts.snapshot;
    let here = |node: NodeId| at.is_none_or(|at| at == node);
    let users = snapshot.buildings.ids().filter(|id| {
        let row = snapshot.buildings[*id];
        let inputs = &facts.defs.methods[row.method].inputs;
        here(row.node) && inputs.iter().any(|used| used.good == good)
    });
    let people = facts.inhabited_pops().filter(|id| {
        let row = snapshot.pops[*id];
        let needs = &facts.defs.professions[row.profession].basic_needs;
        here(row.node) && needs.iter().any(|need| need.good == good)
    });
    let people = people.map(|id| (Subject::Pop(id), Some(Measure::PopSize(id))));
    vec![
        ("Used by", plain(users.map(Subject::Building))),
        ("A basic need of", people.collect()),
    ]
}

fn building(facts: Facts<'_>, id: BuildingId) -> Vec<(&'static str, Vec<Row>)> {
    let row = facts.snapshot.buildings[id];
    let method = &facts.defs.methods[row.method];
    let price = |good| {
        let price = Measure::Price(row.node, good);
        (Subject::Market(row.node, good), Some(price))
    };
    let inputs = method.inputs.iter().map(|used| price(used.good));
    let outputs = method.outputs.iter().map(|made| price(made.good));
    let methods = &facts.defs.buildings[row.building_type].methods;
    let missing = methods
        .iter()
        .filter_map(|method| facts.missing_tech(*method));
    vec![
        ("Makes, price", outputs.collect()),
        ("Uses, price", inputs.collect()),
        company_links::owner_of(facts, id),
        ("Other methods need", plain(missing.map(Subject::Tech))),
        ("See also", plain([Subject::Node(row.node)])),
    ]
}

fn pop(facts: Facts<'_>, id: PopId) -> Vec<(&'static str, Vec<Row>)> {
    let row = facts.snapshot.pops[id];
    let needs = facts.defs.professions[row.profession].basic_needs.iter();
    let needs = needs.map(|need| {
        let price = Measure::Price(row.node, need.good);
        (Subject::Market(row.node, need.good), Some(price))
    });
    let groups = facts.defs.interest_groups.ids();
    let groups = groups.map(|group| (Subject::InterestGroup(group), Measure::Support(id, group)));
    let groups = groups.filter(|(_, share)| facts.value(*share).is_some_and(|share| share > 0.0));
    vec![
        ("Basic needs, price", needs.collect()),
        (
            "Leans to",
            groups.map(|(group, share)| (group, Some(share))).collect(),
        ),
        ("See also", plain([Subject::Node(row.node)])),
    ]
}

fn followers(facts: Facts<'_>, group: IgId) -> Vec<Row> {
    let pops = facts.snapshot.pops.ids();
    let shares = pops.map(|pop| (Subject::Pop(pop), Measure::Support(pop, group)));
    let shares = shares.filter(|(_, share)| facts.value(*share).is_some_and(|share| share > 0.0));
    shares.map(|(pop, share)| (pop, Some(share))).collect()
}

fn tech(facts: Facts<'_>, id: TechId) -> Vec<(&'static str, Vec<Row>)> {
    let requires = facts.defs.techs[id].requires.iter();
    let countries = facts.snapshot.techs.ids();
    let known = countries.filter(|country| facts.snapshot.techs[*country].contains(&id));
    let users = facts.snapshot.buildings.ids().filter(|building| {
        let building_type = facts.snapshot.buildings[*building].building_type;
        let mut methods = facts.defs.buildings[building_type].methods.iter();
        methods.any(|method| facts.defs.methods[*method].unlocked_by == Some(id))
    });
    vec![
        ("Requires", plain(requires.map(|tech| Subject::Tech(*tech)))),
        ("Known by", plain(known.map(Subject::Country))),
        ("Unlocks a method for", plain(users.map(Subject::Building))),
    ]
}
