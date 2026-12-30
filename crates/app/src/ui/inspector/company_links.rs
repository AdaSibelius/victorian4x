//! What a company runs, and which one runs something.

use defs::{BuildingId, CompanyId, LinkId, Measure};

use super::links::{plain, Row};
use crate::facts::Facts;
use crate::selection::Subject;

pub(super) fn company(facts: Facts<'_>, id: CompanyId) -> Vec<(&'static str, Vec<Row>)> {
    let snapshot = facts.snapshot;
    let row = snapshot.companies[id];
    let sites = snapshot.buildings.ids();
    let sites = sites.filter(|site| snapshot.buildings[*site].company == Some(id));
    let sites = sites.map(|site| (Subject::Building(site), Some(Measure::BuildingLevel(site))));
    let links = snapshot.links.ids();
    let links = links.filter(|link| snapshot.links[*link].carriers.contains(&Some(id)));
    let links = links.map(|link| (Subject::Link(link), Some(Measure::LinkEarnings(link))));
    let projects = snapshot.projects.iter();
    let projects = projects.filter(|project| project.company == Some(id));
    let projects = projects.map(|project| {
        let done = Measure::Progress(project.id);
        (Subject::Project(project.id), Some(done))
    });
    let country = row.country.map(Subject::Country);
    vec![
        ("Under construction", projects.collect()),
        ("Places of business, level", sites.collect()),
        ("Links, earnings", links.collect()),
        ("Home", plain([Subject::Node(row.home)])),
        ("Country", plain(country)),
    ]
}

pub(super) fn owner_of(facts: Facts<'_>, building: BuildingId) -> (&'static str, Vec<Row>) {
    let company = facts.snapshot.buildings[building].company;
    ("Belongs to", plain(company.map(Subject::Company)))
}

pub(super) fn carriers_of(facts: Facts<'_>, link: LinkId) -> (&'static str, Vec<Row>) {
    let carriers = facts.carriers_of(link).into_iter();
    ("Run by", plain(carriers.map(Subject::Company)))
}
