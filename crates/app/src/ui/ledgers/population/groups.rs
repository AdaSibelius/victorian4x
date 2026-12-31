//! All pops of a profession, or all at a place, as one row.

use defs::{Measure, PopId};

use super::Pops;
use crate::alerts::HUNGRY;
use crate::facts::numbers::{amount, count};
use crate::facts::Facts;
use crate::selection::Subject;
use crate::shell::{OpenPops, PopsBy, Scope};
use crate::ui::ledgers::grouped::{ends, Group};
use crate::ui::ledgers::listing::{gather, Listing as _};
use crate::ui::ledgers::table::{widths, Cell, Column, Extent};

pub type People = Group<OpenPops, Livings>;

/// How many go hungry, and the two pops that stand for the others: who lives worst and best.
pub struct Livings {
    hungry: Extent,
    worst: PopId,
    best: PopId,
}

pub const BY_PROFESSION: [Column<People>; 7] = [
    People::title("Profession", 118.0),
    PEOPLE,
    HUNGER,
    Column::new(
        "Worst off at",
        93.0,
        Cell::Name(|facts, group| Some(place(facts, group.details.worst))),
    ),
    WORST,
    Column::new(
        "Best off at",
        93.0,
        Cell::Name(|facts, group| Some(place(facts, group.details.best))),
    ),
    BEST,
];

pub const BY_PLACE: [Column<People>; 7] = [
    People::title("Place", widths::PLACE),
    PEOPLE,
    HUNGER,
    Column::new(
        "Worst off",
        93.0,
        Cell::Name(|facts, group| Some(profession(facts, group.details.worst))),
    ),
    WORST,
    Column::new(
        "Best off",
        93.0,
        Cell::Name(|facts, group| Some(profession(facts, group.details.best))),
    ),
    BEST,
];

const PEOPLE: Column<People> = People::extent("People", 155.0);
const HUNGER: Column<People> =
    Column::new("Hungry", 96.0, Cell::Extent(|group| &group.details.hungry));
const WORST: Column<People> = Column::new(
    "Living std",
    widths::LIVING,
    Cell::Number(|_, group| Some(Measure::StandardOfLiving(group.details.worst))),
);
const BEST: Column<People> = Column::new(
    "Living std",
    widths::LIVING,
    Cell::Number(|_, group| Some(Measure::StandardOfLiving(group.details.best))),
);

fn place(facts: Facts<'_>, id: PopId) -> (String, Subject) {
    let node = facts.snapshot.pops[id].node;
    (facts.node(node).to_owned(), Subject::Pop(id))
}

fn profession(facts: Facts<'_>, id: PopId) -> (String, Subject) {
    (facts.profession(id).into_owned(), Subject::Pop(id))
}

pub fn by(facts: Facts<'_>, scope: Scope, by: PopsBy) -> Vec<People> {
    let pops = facts.snapshot.pops.len();
    let sizes = facts.values_of(pops, Measure::PopSize);
    let livings = facts.values_of(pops, Measure::StandardOfLiving);
    let size = |id: &PopId| sizes[*id].unwrap_or(0.0);
    let living = |id: &PopId| livings[*id];
    gather::<Pops>(facts, scope, by, |open, ids| {
        // A pop that nobody is left in is no example of how people live.
        let [worst, best] = ends(ids, |id| living(id).filter(|_| size(id) > 0.0));
        Group {
            title: Pops::title(facts, open),
            extent: people(open, ids, size),
            opens: Some(open),
            details: Livings {
                hungry: hungry(ids, size, living),
                worst,
                best,
            },
        }
    })
}

pub fn people(open: OpenPops, ids: &[PopId], size: impl Fn(&PopId) -> f64) -> Extent {
    // Without anyone, a sum of floats is −0.
    let people = ids.iter().map(size).sum::<f64>() + 0.0;
    let nouns = match open {
        OpenPops::Of(..) => ["place", "places"],
        OpenPops::At(_) => ["profession", "professions"],
    };
    Extent {
        text: format!("{} in {}", count(people), amount(ids.len(), nouns)),
        amount: people,
    }
}

/// Those with too few points for their living, as in the alerts.
pub fn hungry(
    ids: &[PopId],
    size: impl Fn(&PopId) -> f64,
    living: impl Fn(&PopId) -> Option<f64>,
) -> Extent {
    let people: f64 = ids.iter().map(&size).sum();
    let is_hungry = |id: &&PopId| living(id).is_some_and(|points| points < HUNGRY);
    let hungry = ids.iter().filter(is_hungry).map(&size).sum::<f64>() + 0.0;
    let share = 100.0 * hungry / people.max(1.0);
    Extent {
        text: format!("{} ({share:.0}%)", count(hungry)),
        amount: hungry,
    }
}
