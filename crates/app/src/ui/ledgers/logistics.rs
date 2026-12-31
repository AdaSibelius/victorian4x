//! F5: roads, canals, railways, and sea lanes.

mod groups;

use defs::{CompanyId, LinkId, Measure};

use super::listing::{is_in, Columns, GroupOf, Listing};
use super::table::{Cell, Column};
use crate::facts::Facts;
use crate::selection::Subject;
use crate::shell::{LinksBy, OpenLinks, Scope, ShellState};
use crate::ui::orders;

/// Thirteen columns only fit next to the map with shortened names. The pointer shows them in full.
const ALL: [Column<LinkId>; 13] = [
    link(110.0),
    Column::new(
        "Mode",
        53.0,
        Cell::Text(|facts, id| facts.link_mode(*id).to_owned()),
    ),
    LEVEL,
    CAPACITY,
    LOAD,
    COST,
    SURCHARGE,
    DAYS,
    carrier(62.0),
    EARNED,
    CONDITION,
    CARRIES_FIRST,
    UPGRADE,
];
const OF_MODE: [Column<LinkId>; 12] = [
    link(160.0),
    LEVEL,
    CAPACITY,
    LOAD,
    COST,
    SURCHARGE,
    DAYS,
    carrier(72.0),
    EARNED,
    CONDITION,
    CARRIES_FIRST,
    UPGRADE,
];

const fn link(width: f32) -> Column<LinkId> {
    Column::new(
        "Link",
        width,
        Cell::Name(|facts, id| Some((facts.link_ends(*id), Subject::Link(*id)))),
    )
}
const LEVEL: Column<LinkId> = Column::new(
    "Level",
    36.0,
    Cell::Number(|_, id| Some(Measure::LinkLevel(*id))),
);
const CAPACITY: Column<LinkId> = Column::new(
    "Capacity",
    62.0,
    Cell::Number(|_, id| Some(Measure::LinkCapacity(*id))),
);
const LOAD: Column<LinkId> = Column::new(
    "Load",
    47.0,
    Cell::Number(|_, id| Some(Measure::LinkLoad(*id))),
);
const COST: Column<LinkId> = Column::new(
    "Cost/ton",
    50.0,
    Cell::Number(|_, id| Some(Measure::FreightCost(*id))),
);
const SURCHARGE: Column<LinkId> = Column::new(
    "Surcharge",
    58.0,
    Cell::Number(|_, id| Some(Measure::CongestionSurcharge(*id))),
);
const DAYS: Column<LinkId> = Column::new(
    "Days",
    36.0,
    Cell::Number(|_, id| Some(Measure::TransitDays(*id))),
);
const fn carrier(width: f32) -> Column<LinkId> {
    Column::new(
        "Carrier",
        width,
        Cell::Name(|facts, id| {
            let carriers = facts.carriers_of(*id);
            let home = |id: &CompanyId| facts.snapshot.companies[*id].country;
            let homes = carriers.iter().filter_map(home);
            let names: Vec<_> = homes.map(|country| facts.country(country)).collect();
            let first = Subject::Company(*carriers.first()?);
            Some((names.join(" / "), first))
        }),
    )
}
const EARNED: Column<LinkId> = Column::new(
    "Earned",
    54.0,
    Cell::Number(|facts, id| {
        facts.carriers_of(*id).first()?;
        Some(Measure::LinkEarnings(*id))
    }),
);
const CONDITION: Column<LinkId> = Column::new(
    "Condition",
    58.0,
    Cell::Number(|facts, id| {
        facts.carriers_of(*id).first()?;
        Some(Measure::LinkCondition(*id))
    }),
);
const CARRIES_FIRST: Column<LinkId> = Column::new(
    "Carries first",
    76.0,
    Cell::Control(|ui, view, id| orders::priority(ui, view, *id)),
);
const UPGRADE: Column<LinkId> = Column::new(
    "",
    62.0,
    Cell::Control(|ui, view, id| orders::upgrade(ui, view, *id)),
);

pub struct Links;

impl Listing for Links {
    type Row = LinkId;
    type By = LinksBy;
    type Open = OpenLinks;
    type Details = LinkId;

    const NAME: &'static str = "links";
    const OPTIONS: &'static [(LinksBy, &'static str)] =
        &[(LinksBy::Mode, "Mode"), (LinksBy::Nothing, "Nothing")];
    const NOTHING: LinksBy = LinksBy::Nothing;

    fn by(shell: &mut ShellState) -> &mut LinksBy {
        &mut shell.groups.links_by
    }

    fn rows(facts: Facts<'_>, scope: Scope) -> impl Iterator<Item = LinkId> {
        let links = facts.snapshot.links.ids();
        links.filter(move |id| is_listed(facts, scope, *id))
    }

    fn group_of(facts: Facts<'_>, by: LinksBy, id: &LinkId) -> Option<OpenLinks> {
        let mode = facts.defs.scenario.links[*id].mode;
        (by == LinksBy::Mode).then_some(OpenLinks(mode))
    }

    fn groups(facts: Facts<'_>, scope: Scope, by: LinksBy) -> Vec<GroupOf<Self>> {
        groups::by_mode(facts, scope, by)
    }

    fn subject(id: &LinkId) -> Subject {
        Subject::Link(*id)
    }

    /// A place says nothing about a mode, since most places have links of several.
    fn group_about(
        facts: Facts<'_>,
        scope: Scope,
        by: LinksBy,
        chosen: Subject,
    ) -> Option<OpenLinks> {
        let Subject::Link(id) = chosen else {
            return None;
        };
        Self::group_of(facts, by, &id).filter(|_| is_listed(facts, scope, id))
    }

    fn columns(open: Option<OpenLinks>) -> Columns<LinkId> {
        match open {
            Some(_) => ("links_of_mode", &OF_MODE),
            None => ("links", &ALL),
        }
    }

    fn group_columns(_: LinksBy) -> Columns<GroupOf<Self>> {
        ("modes", &groups::BY_MODE)
    }

    fn all_groups(_: LinksBy) -> &'static str {
        "All modes"
    }

    fn title(facts: Facts<'_>, OpenLinks(mode): OpenLinks) -> String {
        facts.defs.link_modes[mode].name.clone()
    }

    fn note(facts: Facts<'_>, _: OpenLinks, ids: &[LinkId]) -> String {
        let surcharge = |id: &LinkId| facts.value(Measure::CongestionSurcharge(*id));
        format!("Crowded {}", groups::crowded(ids, surcharge).text)
    }
}

/// A link of ours has at least one end in our country.
fn is_listed(facts: Facts<'_>, scope: Scope, id: LinkId) -> bool {
    let def = &facts.defs.scenario.links[id];
    is_in(facts, scope, def.from) || is_in(facts, scope, def.to)
}
