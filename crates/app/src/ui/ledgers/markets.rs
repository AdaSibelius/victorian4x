//! F3: the market of every good at every place, by good or by place.

mod groups;

use defs::{MarketRow, Measure};

use super::listing::{is_in, Columns, GroupOf, Listing};
use super::table::{widths, Cell, Column};
use crate::alerts::DEAR;
use crate::facts::Facts;
use crate::selection::Subject;
use crate::shell::{MarketsBy, OpenMarkets, Scope, ShellState};
use groups::Ends;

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
    widths::PLACE,
    Cell::Name(|facts, row| Some((facts.node(row.node).to_owned(), Subject::Node(row.node)))),
);
const PRICE: Column<MarketRow> = Column::new(
    "Price",
    widths::PRICE,
    Cell::Number(|_, row| Some(Measure::Price(row.node, row.good))),
);
const RISE: Column<MarketRow> = Column::new(
    "vs normal",
    widths::VS_NORMAL,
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

pub struct Markets;

impl Listing for Markets {
    type Row = MarketRow;
    type By = MarketsBy;
    type Open = OpenMarkets;
    type Details = Ends;

    const NAME: &'static str = "markets";
    const OPTIONS: &'static [(MarketsBy, &'static str)] = &[
        (MarketsBy::Good, "Good"),
        (MarketsBy::Place, "Place"),
        (MarketsBy::Nothing, "Nothing"),
    ];
    const NOTHING: MarketsBy = MarketsBy::Nothing;

    fn by(shell: &mut ShellState) -> &mut MarketsBy {
        &mut shell.groups.markets_by
    }

    fn rows(facts: Facts<'_>, scope: Scope) -> impl Iterator<Item = MarketRow> {
        let rows = facts.snapshot.markets.iter().copied();
        rows.filter(move |row| is_in(facts, scope, row.node))
    }

    fn group_of(_: Facts<'_>, by: MarketsBy, row: &MarketRow) -> Option<OpenMarkets> {
        match by {
            MarketsBy::Good => Some(OpenMarkets::Of(row.good)),
            MarketsBy::Place => Some(OpenMarkets::At(row.node)),
            MarketsBy::Nothing => None,
        }
    }

    fn groups(facts: Facts<'_>, scope: Scope, by: MarketsBy) -> Vec<GroupOf<Self>> {
        match by {
            MarketsBy::Good => groups::by_good(facts, scope),
            MarketsBy::Place => groups::by_place(facts, scope),
            MarketsBy::Nothing => Vec::new(),
        }
    }

    fn subject(row: &MarketRow) -> Subject {
        subject(row)
    }

    /// A place says nothing about a good, since all of them are traded there.
    fn group_about(
        facts: Facts<'_>,
        scope: Scope,
        by: MarketsBy,
        chosen: Subject,
    ) -> Option<OpenMarkets> {
        match (chosen, by) {
            (Subject::Market(node, _), _) if !is_in(facts, scope, node) => None,
            (Subject::Market(_, good) | Subject::Good(good), MarketsBy::Good) => {
                Some(OpenMarkets::Of(good))
            }
            (Subject::Market(node, _) | Subject::Node(node), MarketsBy::Place) => {
                Some(OpenMarkets::At(node))
            }
            _ => None,
        }
    }

    fn columns(open: Option<OpenMarkets>) -> Columns<MarketRow> {
        match open {
            Some(OpenMarkets::Of(_)) => ("markets_of_good", &OF_GOOD),
            Some(OpenMarkets::At(_)) => ("markets_at_place", &AT_PLACE),
            None => ("markets", &ALL),
        }
    }

    fn group_columns(by: MarketsBy) -> Columns<GroupOf<Self>> {
        match by {
            MarketsBy::Place => ("places", &groups::BY_PLACE),
            _ => ("goods", &groups::BY_GOOD),
        }
    }

    fn all_groups(by: MarketsBy) -> &'static str {
        match by {
            MarketsBy::Place => "All places",
            _ => "All goods",
        }
    }

    fn title(facts: Facts<'_>, open: OpenMarkets) -> String {
        let name = match open {
            OpenMarkets::Of(good) => facts.good(good),
            OpenMarkets::At(node) => facts.node(node),
        };
        name.to_owned()
    }

    fn note(facts: Facts<'_>, open: OpenMarkets, rows: &[MarketRow]) -> String {
        let (short_in, noun) = match open {
            OpenMarkets::Of(_) => ("Short in", "places"),
            OpenMarkets::At(_) => ("Short of", "goods"),
        };
        let short = rows.iter().filter(|row| {
            let rise = facts.value(Measure::PriceOverNormal(row.node, row.good));
            rise.is_some_and(|rise| rise >= DEAR)
        });
        let extent = groups::extent(short.count(), rows.len(), noun);
        format!("{short_in} {extent}")
    }
}
