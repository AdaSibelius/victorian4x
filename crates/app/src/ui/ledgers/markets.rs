//! F3: the market of every good at every place, by good or by place.

mod groups;

use std::sync::Arc;

use defs::{MarketRow, Measure};

use super::table::{Cell, Column, Marks, Table};
use super::{grouped, kept};
use crate::alerts::DEAR;
use crate::facts::Facts;
use crate::selection::Subject;
use crate::shell::{MarketsBy, OpenMarkets, Scope};
use crate::ui::view::View;

const OPTIONS: [(MarketsBy, &str); 3] = [
    (MarketsBy::Good, "Good"),
    (MarketsBy::Place, "Place"),
    (MarketsBy::Nothing, "Nothing"),
];

const ALL: [Column<MarketRow>; 9] = [
    GOOD,
    PLACE,
    PRICE,
    RISE,
    SUPPLY,
    DEMAND,
    STOCK,
    FLOW,
    supplier(190.0),
];
const OF_GOOD: [Column<MarketRow>; 8] = [
    PLACE,
    PRICE,
    RISE,
    SUPPLY,
    DEMAND,
    STOCK,
    FLOW,
    supplier(260.0),
];
const AT_PLACE: [Column<MarketRow>; 8] = [
    GOOD,
    PRICE,
    RISE,
    SUPPLY,
    DEMAND,
    STOCK,
    FLOW,
    supplier(260.0),
];

const GOOD: Column<MarketRow> = Column::new(
    "Good",
    118.0,
    Cell::Name(|facts, row| Some((facts.good(row.good).to_owned(), subject(row)))),
);
const PLACE: Column<MarketRow> = Column::new(
    "Place",
    118.0,
    Cell::Name(|facts, row| Some((facts.node(row.node).to_owned(), Subject::Node(row.node)))),
);
const PRICE: Column<MarketRow> = Column::new(
    "Price",
    62.0,
    Cell::Number(|_, row| Some(Measure::Price(row.node, row.good))),
);
const RISE: Column<MarketRow> = Column::new(
    "vs normal",
    60.0,
    Cell::Number(|_, row| Some(Measure::PriceOverNormal(row.node, row.good))),
);
const SUPPLY: Column<MarketRow> = Column::new(
    "Supply",
    56.0,
    Cell::Number(|_, row| Some(Measure::Supply(row.node, row.good))),
);
const DEMAND: Column<MarketRow> = Column::new(
    "Demand",
    58.0,
    Cell::Number(|_, row| Some(Measure::Demand(row.node, row.good))),
);
const STOCK: Column<MarketRow> = Column::new(
    "Stock",
    52.0,
    Cell::Number(|_, row| Some(Measure::Stock(row.node, row.good))),
);
const FLOW: Column<MarketRow> = Column::new(
    "Net flow",
    60.0,
    Cell::Number(|_, row| Some(Measure::NetFlow(row.node, row.good))),
);
const fn supplier(width: f32) -> Column<MarketRow> {
    Column::new(
        "Top supplier",
        width,
        Cell::Name(|facts, row| {
            let supplier = row.top_supplier?;
            Some((facts.building(supplier), Subject::Building(supplier)))
        }),
    )
}

fn subject(row: &MarketRow) -> Subject {
    Subject::Market(row.node, row.good)
}

impl OpenMarkets {
    fn holds(self, row: &MarketRow) -> bool {
        match self {
            Self::Of(good) => row.good == good,
            Self::At(node) => row.node == node,
        }
    }

    fn name(self, facts: Facts<'_>) -> &str {
        match self {
            Self::Of(good) => facts.good(good),
            Self::At(node) => facts.node(node),
        }
    }
}

/// Markets one by one.
struct Listed {
    rows: Vec<MarketRow>,
    short: usize,
}

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    let (scope, by) = (view.shell.scope, view.shell.markets_by);
    // What was open may be out of scope by now; the list of all groups then takes its place.
    let open = view.shell.open_markets;
    let open = open.map(|open| (open, listed(ui, view, Some(open))));
    let open = open.filter(|(_, listed)| !listed.rows.is_empty());
    ui.horizontal(|ui| {
        if let Some((open, listed)) = &open {
            let (all, short, noun) = match open {
                OpenMarkets::Of(_) => ("All goods", "Short in", "places"),
                OpenMarkets::At(_) => ("All places", "Short of", "goods"),
            };
            let name = open.name(view.facts);
            grouped::way_back::<OpenMarkets>(ui, view, &[(all, None)], name);
            let extent = groups::extent(listed.short, listed.rows.len(), noun);
            ui.weak(format!("{short} {extent}"));
        }
        if let Some(by) = grouped::choice(ui, by, &OPTIONS) {
            view.shell.markets_by = by;
            view.shell.open_markets = None;
        }
    });

    let (open, listed) = match (open, by) {
        (Some((open, listed)), _) => (Some(open), listed),
        (None, MarketsBy::Nothing) => (None, listed(ui, view, None)),
        (None, _) => return list_groups(ui, view, by),
    };
    let (id, columns): (_, &[_]) = match open {
        Some(OpenMarkets::Of(_)) => ("markets_of_good", &OF_GOOD),
        Some(OpenMarkets::At(_)) => ("markets_at_place", &AT_PLACE),
        None => ("markets", &ALL),
    };
    let table = Table {
        id,
        list: Some(egui::Id::new((open, scope))),
        columns,
        marks: Marks::Subjects(|row| Some(subject(row))),
    };
    table.show(ui, view, &listed.rows);
}

fn listed(ui: &egui::Ui, view: &View<'_>, open: Option<OpenMarkets>) -> Arc<Listed> {
    let (facts, scope) = (view.facts, view.shell.scope);
    let id = egui::Id::new("listed_markets");
    kept::once(ui, facts, id, (scope, open), || {
        let rows = facts.snapshot.markets.iter();
        let rows = rows.filter(|row| open.is_none_or(|open| open.holds(row)));
        let rows = rows.filter(|row| scope == Scope::World || facts.is_ours(row.node));
        let rows: Vec<_> = rows.copied().collect();
        let is_short = |row: &&MarketRow| {
            let rise = facts.value(Measure::PriceOverNormal(row.node, row.good));
            rise.is_some_and(|rise| rise >= DEAR)
        };
        // Only the title of a group says it.
        let short = open.map_or(0, |_| rows.iter().filter(is_short).count());
        Listed { rows, short }
    })
}

fn list_groups(ui: &mut egui::Ui, view: &mut View<'_>, by: MarketsBy) {
    let (facts, scope) = (view.facts, view.shell.scope);
    let (id, columns) = match by {
        MarketsBy::Place => ("places", &groups::BY_PLACE),
        _ => ("goods", &groups::BY_GOOD),
    };
    let kept = egui::Id::new("market_groups");
    let groups = kept::once(ui, facts, kept, (scope, by), || match by {
        MarketsBy::Place => groups::by_place(facts, scope),
        _ => groups::by_good(facts, scope),
    });
    let chosen = view.shell.selection.map(|selection| selection.subject);
    let table = Table {
        id,
        list: Some(egui::Id::new(scope)),
        columns,
        marks: Marks::These(&|group| {
            let holds = |chosen| {
                let opens = group.opens;
                opens.is_some_and(|open| about(facts, scope, open, chosen))
            };
            chosen.is_some_and(holds)
        }),
    };
    table.show(ui, view, &groups);
}

/// Whether the selected subject is this group or one of its rows. A place says nothing about a
/// good, since all of them are traded there.
fn about(facts: Facts<'_>, scope: Scope, open: OpenMarkets, chosen: Subject) -> bool {
    match (chosen, open) {
        (Subject::Market(node, good), _) => {
            let listed = scope == Scope::World || facts.is_ours(node);
            listed && (open == OpenMarkets::Of(good) || open == OpenMarkets::At(node))
        }
        (Subject::Good(good), OpenMarkets::Of(own)) => good == own,
        (Subject::Node(node), OpenMarkets::At(own)) => node == own,
        _ => false,
    }
}
