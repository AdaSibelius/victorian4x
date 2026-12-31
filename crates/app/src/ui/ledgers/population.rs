//! F6: who lives where, and how well.

mod groups;

use defs::{IgId, Livelihood, Measure, PopId};

use super::listing::{self, is_in, Columns, GroupOf, Listing};
use super::table::{widths, Cell, Column};
use crate::facts::Facts;
use crate::selection::Subject;
use crate::shell::{OpenPops, PopsBy, Scope, ShellState};
use crate::ui::view::View;
use groups::Livings;

const ALL: [Column<PopId>; 9] = [
    PROFESSION, PLACE, PEOPLE, SAVINGS, LIVING, WAGE, NO_LIVING, LEANS_TO, SHARE,
];
const OF_PROFESSION: [Column<PopId>; 8] = [
    PLACE, PEOPLE, SAVINGS, LIVING, WAGE, NO_LIVING, LEANS_TO, SHARE,
];
const AT_PLACE: [Column<PopId>; 8] = [
    PROFESSION, PEOPLE, SAVINGS, LIVING, WAGE, NO_LIVING, LEANS_TO, SHARE,
];

const PROFESSION: Column<PopId> = Column::new(
    "Profession",
    124.0,
    Cell::Name(|facts, id| Some((facts.profession(*id).into_owned(), Subject::Pop(*id)))),
);
const PLACE: Column<PopId> = Column::new(
    "Place",
    widths::PLACE,
    Cell::Name(|facts, id| {
        let node = facts.snapshot.pops[*id].node;
        Some((facts.node(node).to_owned(), Subject::Node(node)))
    }),
);
const PEOPLE: Column<PopId> = Column::new(
    "People",
    64.0,
    Cell::Number(|_, id| Some(Measure::PopSize(*id))),
);
const SAVINGS: Column<PopId> = Column::new(
    "Savings",
    72.0,
    Cell::Number(|_, id| Some(Measure::Wealth(*id))),
);
const LIVING: Column<PopId> = Column::new(
    "Living std",
    widths::LIVING,
    Cell::Number(|_, id| Some(Measure::StandardOfLiving(*id))),
);
const WAGE: Column<PopId> =
    Column::new("Wage", 54.0, Cell::Number(|_, id| Some(Measure::Wage(*id))));
const NO_LIVING: Column<PopId> = Column::new(
    "No living",
    72.0,
    Cell::Number(|_, id| Some(Measure::Unemployment(*id))),
);
const LEANS_TO: Column<PopId> = Column::new(
    "Leans to",
    96.0,
    Cell::Name(|facts, id| {
        let group = favorite(facts, *id)?;
        let subject = Subject::InterestGroup(group);
        Some((facts.subject(subject), subject))
    }),
);
const SHARE: Column<PopId> = Column::new(
    "Share",
    52.0,
    Cell::Number(|facts, id| Some(Measure::Support(*id, favorite(facts, *id)?))),
);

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

pub struct Pops;

impl Listing for Pops {
    type Row = PopId;
    type By = PopsBy;
    type Open = OpenPops;
    type Details = Livings;

    const NAME: &'static str = "pops";
    const OPTIONS: &'static [(PopsBy, &'static str)] = &[
        (PopsBy::Profession, "Profession"),
        (PopsBy::Place, "Place"),
        (PopsBy::Nothing, "Nothing"),
    ];
    const NOTHING: PopsBy = PopsBy::Nothing;

    fn by(shell: &mut ShellState) -> &mut PopsBy {
        &mut shell.groups.pops_by
    }

    fn rows(facts: Facts<'_>, scope: Scope) -> impl Iterator<Item = PopId> {
        let pops = facts.inhabited_pops();
        pops.filter(move |id| is_in(facts, scope, facts.snapshot.pops[*id].node))
    }

    fn group_of(facts: Facts<'_>, by: PopsBy, id: &PopId) -> Option<OpenPops> {
        let row = facts.snapshot.pops[*id];
        match by {
            PopsBy::Profession => Some(OpenPops::Of(row.profession, row.enslaved)),
            PopsBy::Place => Some(OpenPops::At(row.node)),
            PopsBy::Nothing => None,
        }
    }

    fn groups(facts: Facts<'_>, scope: Scope, by: PopsBy) -> Vec<GroupOf<Self>> {
        groups::by(facts, scope, by)
    }

    fn subject(id: &PopId) -> Subject {
        Subject::Pop(*id)
    }

    /// A place says nothing about a profession, since people of all of them live there.
    fn group_about(
        facts: Facts<'_>,
        scope: Scope,
        by: PopsBy,
        chosen: Subject,
    ) -> Option<OpenPops> {
        match chosen {
            Subject::Pop(id) if is_in(facts, scope, facts.snapshot.pops[id].node) => {
                Self::group_of(facts, by, &id)
            }
            Subject::Node(node) if by == PopsBy::Place => Some(OpenPops::At(node)),
            _ => None,
        }
    }

    fn columns(open: Option<OpenPops>) -> Columns<PopId> {
        match open {
            Some(OpenPops::Of(..)) => ("pops_of_profession", &OF_PROFESSION),
            Some(OpenPops::At(_)) => ("pops_at_place", &AT_PLACE),
            None => ("pops", &ALL),
        }
    }

    fn group_columns(by: PopsBy) -> Columns<GroupOf<Self>> {
        match by {
            PopsBy::Place => ("places_of_pops", &groups::BY_PLACE),
            _ => ("professions", &groups::BY_PROFESSION),
        }
    }

    fn all_groups(by: PopsBy) -> &'static str {
        match by {
            PopsBy::Place => "All places",
            _ => "All professions",
        }
    }

    fn title(facts: Facts<'_>, open: OpenPops) -> String {
        match open {
            OpenPops::Of(profession, enslaved) => {
                facts.people_of(profession, enslaved).into_owned()
            }
            OpenPops::At(node) => facts.node(node).to_owned(),
        }
    }

    fn note(facts: Facts<'_>, open: OpenPops, ids: &[PopId]) -> String {
        let size = |id: &PopId| facts.value(Measure::PopSize(*id)).unwrap_or(0.0);
        let living = |id: &PopId| facts.value(Measure::StandardOfLiving(*id));
        let people = groups::people(open, ids, size).text;
        let hungry = groups::hungry(ids, size, living).text;
        format!("{people}, hungry {hungry}")
    }
}

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    livings(ui, view);
    listing::show::<Pops>(ui, view);
}
