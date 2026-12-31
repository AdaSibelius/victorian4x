//! All links of a mode as one row.

use defs::{LinkId, Measure};

use super::Links;
use crate::facts::numbers::count;
use crate::facts::Facts;
use crate::selection::Subject;
use crate::shell::{LinksBy, OpenLinks, Scope};
use crate::ui::ledgers::grouped::{ends, Group};
use crate::ui::ledgers::listing::{gather, Listing as _};
use crate::ui::ledgers::table::{widths, Cell, Column, Extent};

/// A mode names its fullest link, which stands for the others.
type Mode = Group<OpenLinks, LinkId>;

pub const BY_MODE: [Column<Mode>; 7] = [
    Mode::title("Mode", 110.0),
    Mode::extent("Crowded", 130.0),
    Column::new(
        "Fullest",
        200.0,
        Cell::Name(|facts, group| {
            let id = group.details;
            Some((facts.link_ends(id), Subject::Link(id)))
        }),
    ),
    Column::new(
        "Load",
        widths::LOAD,
        Cell::Number(|_, group| Some(Measure::LinkLoad(group.details))),
    ),
    Column::new(
        "Capacity",
        widths::CAPACITY,
        Cell::Number(|_, group| Some(Measure::LinkCapacity(group.details))),
    ),
    Column::new(
        "Cost/ton",
        widths::COST,
        Cell::Number(|_, group| Some(Measure::FreightCost(group.details))),
    ),
    Column::new(
        "Surcharge",
        74.0,
        Cell::Number(|_, group| Some(Measure::CongestionSurcharge(group.details))),
    ),
];

pub fn by_mode(facts: Facts<'_>, scope: Scope, by: LinksBy) -> Vec<Mode> {
    let links = facts.snapshot.links.len();
    let loads = facts.values_of(links, Measure::LinkLoad);
    let surcharges = facts.values_of(links, Measure::CongestionSurcharge);
    gather::<Links>(facts, scope, by, |open, ids| {
        let [_, fullest] = ends(ids, |id| loads[*id]);
        Group {
            title: Links::title(facts, open),
            extent: crowded(ids, |id| surcharges[*id]),
            opens: Some(open),
            details: fullest,
        }
    })
}

/// Those that charge more because they are full, as in the alerts.
pub fn crowded(ids: &[LinkId], surcharge: impl Fn(&LinkId) -> Option<f64>) -> Extent {
    let is_crowded = |id: &&LinkId| surcharge(id).is_some_and(|pounds| pounds > 0.0);
    let crowded = ids.iter().filter(is_crowded).count() as f64;
    Extent {
        text: format!("{} of {} links", count(crowded), count(ids.len() as f64)),
        amount: crowded,
    }
}
