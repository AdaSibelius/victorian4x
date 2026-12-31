//! All buildings of a type, or all at a place, as one row.

use defs::{BuildingId, Measure};

use super::{product, Buildings};
use crate::alerts::{FIRST_WORKDAY, IDLE};
use crate::facts::numbers::count;
use crate::facts::Facts;
use crate::selection::Subject;
use crate::shell::{BuildingsBy, OpenBuildings, Scope};
use crate::ui::ledgers::grouped::{ends, Group};
use crate::ui::ledgers::listing::{gather, Listing as _};
use crate::ui::ledgers::table::{widths, Cell, Column, Extent};

/// The building with the most workers, which stands for the others.
pub struct Busiest(BuildingId);

type Heap = Group<OpenBuildings, Busiest>;

pub const BY_TYPE: [Column<Heap>; 7] = [
    Heap::title("Type", 196.0),
    IDLE_ONES,
    Column::new(
        "Most workers at",
        104.0,
        Cell::Name(|facts, group| {
            let id = group.details.0;
            let node = facts.snapshot.buildings[id].node;
            Some((facts.node(node).to_owned(), Subject::Building(id)))
        }),
    ),
    WORKERS,
    LEVEL,
    MAKES,
    OUTPUT,
];

pub const BY_PLACE: [Column<Heap>; 7] = [
    Heap::title("Place", widths::PLACE),
    IDLE_ONES,
    Column::new(
        "Most workers in",
        183.0,
        Cell::Name(|facts, group| {
            let id = group.details.0;
            Some((facts.building_type(id).to_owned(), Subject::Building(id)))
        }),
    ),
    WORKERS,
    LEVEL,
    MAKES,
    OUTPUT,
];

const IDLE_ONES: Column<Heap> = Heap::extent("Idle", 130.0);
const WORKERS: Column<Heap> = Column::new(
    "Workers",
    widths::WORKERS,
    Cell::Number(|_, group| Some(Measure::Workers(group.details.0))),
);
const LEVEL: Column<Heap> = Column::new(
    "Level",
    widths::LEVEL,
    Cell::Number(|_, group| Some(Measure::BuildingLevel(group.details.0))),
);
const MAKES: Column<Heap> = Column::new(
    "Makes",
    104.0,
    Cell::Name(|facts, group| {
        let id = group.details.0;
        let good = product(facts, id)?;
        let market = Subject::Market(facts.snapshot.buildings[id].node, good);
        Some((facts.good(good).to_owned(), market))
    }),
);
const OUTPUT: Column<Heap> = Column::new(
    "Output",
    widths::OUTPUT,
    Cell::Number(|facts, group| {
        let id = group.details.0;
        Some(Measure::Output(id, product(facts, id)?))
    }),
);

pub fn by(facts: Facts<'_>, scope: Scope, by: BuildingsBy) -> Vec<Heap> {
    let workers = facts.values_of(facts.snapshot.buildings.len(), Measure::Workers);
    gather::<Buildings>(facts, scope, by, |open, ids| {
        let [_, most] = ends(ids, |id| workers[*id]);
        Group {
            title: Buildings::title(facts, open),
            extent: idle(facts, ids, |id| workers[*id]),
            opens: Some(open),
            details: Busiest(most),
        }
    })
}

/// Those without workers, as in the alerts: none of them before anyone can work.
pub fn idle(
    facts: Facts<'_>,
    ids: &[BuildingId],
    workers: impl Fn(&BuildingId) -> Option<f64>,
) -> Extent {
    let has_begun = facts.snapshot.days_elapsed >= FIRST_WORKDAY;
    let is_idle = |id: &&BuildingId| workers(id).is_some_and(|people| people < IDLE);
    let idle = ids.iter().filter(|id| has_begun && is_idle(id)).count() as f64;
    Extent {
        text: format!("{} of {} buildings", count(idle), count(ids.len() as f64)),
        amount: idle,
    }
}
