//! What countries, treaties, wars, and fronts are connected to.

use defs::{Arm, CountryId, FrontId, Measure, Mission, TreatyId, TreatyPhase, WarId, WarPhase};

use super::links::{plain, Row};
use crate::facts::Facts;
use crate::selection::Subject;

pub(super) fn country(facts: Facts<'_>, id: CountryId) -> Vec<(&'static str, Vec<Row>)> {
    let snapshot = facts.snapshot;
    let nodes = snapshot.owners.ids();
    let nodes = nodes.filter(|node| snapshot.owners[*node] == Some(id));
    let techs = snapshot.techs[id].iter();
    let treaties = snapshot.treaties.ids().filter(|treaty| {
        let row = &snapshot.treaties[*treaty];
        row.countries.contains(&id) && row.phase != TreatyPhase::Over
    });
    let wars = snapshot.wars.ids().filter(|war| {
        let row = &snapshot.wars[*war];
        row.side_of(id).is_some() && row.phase != WarPhase::Over
    });
    vec![
        ("Conflicts", plain(wars.map(Subject::War))),
        ("Treaties and offers", plain(treaties.map(Subject::Treaty))),
        ("Places", plain(nodes.map(Subject::Node))),
        ("Known techs", plain(techs.map(|tech| Subject::Tech(*tech)))),
    ]
}

pub(super) fn treaty(facts: Facts<'_>, id: TreatyId) -> Vec<(&'static str, Vec<Row>)> {
    let row = &facts.snapshot.treaties[id];
    vec![("Between", plain(row.countries.map(Subject::Country)))]
}

pub(super) fn war(facts: Facts<'_>, id: WarId) -> Vec<(&'static str, Vec<Row>)> {
    let snapshot = facts.snapshot;
    let row = &snapshot.wars[id];
    let side = |side: usize| {
        let members = row.sides[side].members.iter();
        let members = members.map(|country| {
            let power = Measure::NationalPower(*country);
            (Subject::Country(*country), Some(power))
        });
        members.collect()
    };
    let claims = row.sides.iter().flat_map(|side| &side.claims);
    let nodes = claims.filter_map(|claim| claim.demand.node());
    let fronts = snapshot.fronts.ids();
    let fronts = fronts.filter(|front| snapshot.fronts[*front].war == id);
    let fronts = fronts.filter(|front| snapshot.fronts[*front].open);
    let fronts = fronts.map(|front| (Subject::Front(front), Some(Measure::FrontPosition(front))));
    vec![
        ("Made the demands, power", side(0)),
        ("Against, power", side(1)),
        ("Demanded", plain(nodes.map(Subject::Node))),
        ("Fronts", fronts.collect()),
    ]
}

pub(super) fn front(facts: Facts<'_>, id: FrontId) -> Vec<(&'static str, Vec<Row>)> {
    let snapshot = facts.snapshot;
    let row = snapshot.fronts[id];
    let forces = |wanted: &dyn Fn(Option<Mission>) -> bool, arm: Arm| {
        let ids = snapshot.formations.ids();
        let ids = ids.filter(|force| wanted(snapshot.formations[*force].mission));
        let ids =
            ids.filter(|force| facts.design_arm(snapshot.formations[*force].design) == Some(arm));
        ids.map(|force| (Subject::Formation(force), Some(Measure::Power(force))))
            .collect()
    };
    let attack = |mission| mission == Some(Mission::Front(id));
    let patrol = |mission| mission == Some(Mission::SeaLane(row.link));
    vec![
        ("Attacking, power", forces(&attack, Arm::Armies)),
        ("On patrol, power", forces(&patrol, Arm::Ships)),
        ("Between", plain(row.ends.map(Subject::Node))),
        (
            "See also",
            plain([Subject::Link(row.link), Subject::War(row.war)]),
        ),
    ]
}
