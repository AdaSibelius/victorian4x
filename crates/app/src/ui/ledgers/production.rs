//! F4: buildings and what they make, above the construction queues.

mod groups;
mod queue;

use defs::{BuildingId, GoodId, Measure};

use super::listing::{self, is_in, Columns, GroupOf, Listing};
use super::table::{widths, Cell, Column};
use crate::facts::Facts;
use crate::selection::Subject;
use crate::shell::{BuildingsBy, OpenBuildings, Scope, ShellState};
use crate::ui::orders;
use crate::ui::view::View;
use groups::Busiest;

pub use queue::queue;

const ALL: [Column<BuildingId>; 9] = [
    building(150.0),
    place(94.0),
    LEVEL,
    makes(108.0),
    OUTPUT,
    WORKERS,
    EQUIPMENT,
    method(150.0),
    EXPAND,
];
const OF_TYPE: [Column<BuildingId>; 8] = [
    place(widths::PLACE),
    LEVEL,
    makes(118.0),
    OUTPUT,
    WORKERS,
    EQUIPMENT,
    method(200.0),
    EXPAND,
];
const AT_PLACE: [Column<BuildingId>; 8] = [
    building(190.0),
    LEVEL,
    makes(118.0),
    OUTPUT,
    WORKERS,
    EQUIPMENT,
    method(190.0),
    EXPAND,
];

const fn building(width: f32) -> Column<BuildingId> {
    Column::new(
        "Building",
        width,
        Cell::Name(|facts, id| Some((facts.building_type(*id).to_owned(), Subject::Building(*id)))),
    )
}
const fn place(width: f32) -> Column<BuildingId> {
    Column::new(
        "Place",
        width,
        Cell::Name(|facts, id| {
            let node = facts.snapshot.buildings[*id].node;
            Some((facts.node(node).to_owned(), Subject::Node(node)))
        }),
    )
}
const LEVEL: Column<BuildingId> = Column::new(
    "Level",
    widths::LEVEL,
    Cell::Number(|_, id| Some(Measure::BuildingLevel(*id))),
);
const fn makes(width: f32) -> Column<BuildingId> {
    Column::new(
        "Makes",
        width,
        Cell::Name(|facts, id| {
            let good = product(facts, *id)?;
            let market = Subject::Market(facts.snapshot.buildings[*id].node, good);
            Some((facts.good(good).to_owned(), market))
        }),
    )
}
const OUTPUT: Column<BuildingId> = Column::new(
    "Output",
    widths::OUTPUT,
    Cell::Number(|facts, id| Some(Measure::Output(*id, product(facts, *id)?))),
);
const WORKERS: Column<BuildingId> = Column::new(
    "Workers",
    widths::WORKERS,
    Cell::Number(|_, id| Some(Measure::Workers(*id))),
);
const EQUIPMENT: Column<BuildingId> = Column::new(
    "Equipment",
    74.0,
    Cell::Number(|_, id| Some(Measure::EquipmentCondition(*id))),
);
const fn method(width: f32) -> Column<BuildingId> {
    Column::new(
        "Method",
        width,
        Cell::Control(|ui, view, id| orders::method(ui, view, *id)),
    )
}
const EXPAND: Column<BuildingId> = Column::new(
    "",
    56.0,
    Cell::Control(|ui, view, id| orders::expand(ui, view, *id)),
);

/// The good a building is known for: the first one its method lists.
fn product(facts: Facts<'_>, id: BuildingId) -> Option<GoodId> {
    let method = facts.snapshot.buildings[id].method;
    let outputs = &facts.defs.methods[method].outputs;
    outputs.first().map(|output| output.good)
}

pub struct Buildings;

impl Listing for Buildings {
    type Row = BuildingId;
    type By = BuildingsBy;
    type Open = OpenBuildings;
    type Details = Busiest;

    const NAME: &'static str = "buildings";
    const OPTIONS: &'static [(BuildingsBy, &'static str)] = &[
        (BuildingsBy::Type, "Type"),
        (BuildingsBy::Place, "Place"),
        (BuildingsBy::Nothing, "Nothing"),
    ];
    const NOTHING: BuildingsBy = BuildingsBy::Nothing;

    fn by(shell: &mut ShellState) -> &mut BuildingsBy {
        &mut shell.groups.buildings_by
    }

    fn rows(facts: Facts<'_>, scope: Scope) -> impl Iterator<Item = BuildingId> {
        let buildings = &facts.snapshot.buildings;
        let ids = buildings.ids();
        ids.filter(move |id| is_in(facts, scope, buildings[*id].node))
    }

    fn group_of(facts: Facts<'_>, by: BuildingsBy, id: &BuildingId) -> Option<OpenBuildings> {
        let row = facts.snapshot.buildings[*id];
        match by {
            BuildingsBy::Type => Some(OpenBuildings::Of(row.building_type)),
            BuildingsBy::Place => Some(OpenBuildings::At(row.node)),
            BuildingsBy::Nothing => None,
        }
    }

    fn groups(facts: Facts<'_>, scope: Scope, by: BuildingsBy) -> Vec<GroupOf<Self>> {
        groups::by(facts, scope, by)
    }

    fn subject(id: &BuildingId) -> Subject {
        Subject::Building(*id)
    }

    fn group_about(
        facts: Facts<'_>,
        scope: Scope,
        by: BuildingsBy,
        chosen: Subject,
    ) -> Option<OpenBuildings> {
        match chosen {
            Subject::Building(id) if is_in(facts, scope, facts.snapshot.buildings[id].node) => {
                Self::group_of(facts, by, &id)
            }
            Subject::Node(node) if by == BuildingsBy::Place => Some(OpenBuildings::At(node)),
            _ => None,
        }
    }

    fn columns(open: Option<OpenBuildings>) -> Columns<BuildingId> {
        match open {
            Some(OpenBuildings::Of(_)) => ("buildings_of_type", &OF_TYPE),
            Some(OpenBuildings::At(_)) => ("buildings_at_place", &AT_PLACE),
            None => ("buildings", &ALL),
        }
    }

    fn group_columns(by: BuildingsBy) -> Columns<GroupOf<Self>> {
        match by {
            BuildingsBy::Place => ("places_of_buildings", &groups::BY_PLACE),
            _ => ("building_types", &groups::BY_TYPE),
        }
    }

    fn all_groups(by: BuildingsBy) -> &'static str {
        match by {
            BuildingsBy::Place => "All places",
            _ => "All types",
        }
    }

    fn title(facts: Facts<'_>, open: OpenBuildings) -> String {
        match open {
            OpenBuildings::Of(building_type) => facts.defs.buildings[building_type].name.clone(),
            OpenBuildings::At(node) => facts.node(node).to_owned(),
        }
    }

    fn note(facts: Facts<'_>, _: OpenBuildings, ids: &[BuildingId]) -> String {
        let workers = |id: &BuildingId| facts.value(Measure::Workers(*id));
        format!("Idle {}", groups::idle(facts, ids, workers).text)
    }
}

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    super::lower_half(ui, "construction", |ui| {
        ui.horizontal(|ui| {
            ui.strong("Construction");
            orders::construct(ui, view);
        });
        queue(ui, view);
    });
    listing::show::<Buildings>(ui, view);
}
