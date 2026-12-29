//! F6: who lives where, and how well.

use defs::{IgId, Livelihood, Measure, PopId};

use super::table::{self, Cell, Column};
use crate::facts::Facts;
use crate::selection::Subject;
use crate::shell::Scope;
use crate::ui::view::View;

const COLUMNS: [Column<PopId>; 9] = [
    Column::new(
        "Profession",
        112.0,
        Cell::Name(|facts, id| Some((facts.profession(*id).into_owned(), Subject::Pop(*id)))),
    ),
    Column::new(
        "Node",
        78.0,
        Cell::Name(|facts, id| {
            let node = facts.snapshot.pops[*id].node;
            Some((facts.node(node).to_owned(), Subject::Node(node)))
        }),
    ),
    Column::new(
        "People",
        64.0,
        Cell::Number(|_, id| Some(Measure::PopSize(*id))),
    ),
    Column::new(
        "Savings",
        72.0,
        Cell::Number(|_, id| Some(Measure::Wealth(*id))),
    ),
    Column::new(
        "Living std",
        70.0,
        Cell::Number(|_, id| Some(Measure::StandardOfLiving(*id))),
    ),
    Column::new("Wage", 54.0, Cell::Number(|_, id| Some(Measure::Wage(*id)))),
    Column::new(
        "No living",
        84.0,
        Cell::Number(|_, id| Some(Measure::Unemployment(*id))),
    ),
    Column::new(
        "Leans to",
        96.0,
        Cell::Name(|facts, id| {
            let group = favorite(facts, *id)?;
            let subject = Subject::InterestGroup(group);
            Some((facts.subject(subject), subject))
        }),
    ),
    Column::new(
        "Share",
        52.0,
        Cell::Number(|facts, id| Some(Measure::Support(*id, favorite(facts, *id)?))),
    ),
];

/// The interest group most of a pop leans to. The derivation of its share lists the others.
fn favorite(facts: Facts<'_>, id: PopId) -> Option<IgId> {
    let share = |group: &IgId| facts.value(Measure::Support(id, *group));
    let groups = facts.defs.interest_groups.ids();
    let groups = groups.filter(|group| share(group).is_some());
    groups.max_by(|a, b| {
        let order = share(a).partial_cmp(&share(b));
        // Of equals, the first one listed.
        order.unwrap_or(std::cmp::Ordering::Equal).then(b.cmp(a))
    })
}

/// What the workers of our country live on. Everyone is in one of these.
fn livings(ui: &mut egui::Ui, view: &mut View<'_>) {
    let Some(country) = view.facts.player() else {
        return;
    };
    let by = |living| Measure::LivingBy(country, living);
    let lives = |living: &Livelihood| {
        view.facts
            .value(by(*living))
            .is_some_and(|share| share > 0.0)
    };
    // What the law of the land or of labor rules out would only take up space.
    let on_terms = [
        ("Own plot", Livelihood::Land),
        ("Rented plot", Livelihood::Rented),
        ("Serfs", Livelihood::Serfdom),
        ("Enslaved", Livelihood::Slavery),
    ];
    let on_terms = on_terms.into_iter().filter(|(_, living)| lives(living));
    let always = [
        ("Jobs", Livelihood::Job),
        ("Transport", Livelihood::Transport),
        ("Building", Livelihood::Building),
        ("Officials, teachers, clergy", Livelihood::Office),
        ("Soldiers", Livelihood::Army),
        ("Service", Livelihood::Service),
        ("Property", Livelihood::Property),
    ];
    let shares = always.into_iter().chain(on_terms);
    let shares = shares.map(|(label, living)| (label, by(living)));
    let without = ("No living", Measure::NationalUnemployment(country));
    let shares: Vec<_> = shares.chain([without]).collect();
    super::numbers(ui, view, &shares);
    ui.separator();
}

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    livings(ui, view);
    let (facts, scope) = (view.facts, view.shell.scope);
    let ids = facts.inhabited_pops();
    let ids =
        ids.filter(|id| scope == Scope::World || facts.is_ours(facts.snapshot.pops[*id].node));
    let rows = ids.collect();
    let subject = |id: &PopId| Some(Subject::Pop(*id));
    table::show(ui, view, "pops", &COLUMNS, subject, rows);
}
