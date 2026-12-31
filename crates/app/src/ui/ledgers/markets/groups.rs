//! All markets of a good, or all at a place, as one row.

mod spans;

use defs::{Id, Measure};

use crate::facts::Facts;
use crate::selection::Subject;
use crate::shell::{OpenMarkets, Scope};
use crate::ui::ledgers::grouped::Group;
use crate::ui::ledgers::table::{widths, Cell, Column, Extent};
use spans::{Market, Span};

pub type Markets = Group<OpenMarkets, Ends>;

/// The two markets that stand for the others: of one good, where it is dearest and cheapest, and
/// at one place, what costs the most and the least against its normal price.
pub struct Ends {
    most: Market,
    least: Market,
}

pub const BY_GOOD: [Column<Markets>; 7] = [
    Markets::title("Good", 135.0),
    Markets::extent("Short in", 118.0),
    Column::new(
        "Dearest at",
        118.0,
        Cell::Name(|facts, group| place(facts, group.details.most)),
    ),
    Column::new("Price", 66.0, MOST_PRICE),
    Column::new("vs normal", 62.0, MOST_RISE),
    Column::new(
        "Cheapest at",
        118.0,
        Cell::Name(|facts, group| place(facts, group.details.least)),
    ),
    Column::new(
        "Price",
        widths::PRICE,
        Cell::Number(|_, group| {
            let (node, good) = group.details.least;
            Some(Measure::Price(node, good))
        }),
    ),
];

pub const BY_PLACE: [Column<Markets>; 7] = [
    Markets::title("Place", widths::PLACE),
    Markets::extent("Short of", 118.0),
    Column::new(
        "Most short of",
        118.0,
        Cell::Name(|facts, group| good(facts, group.details.most)),
    ),
    Column::new("Price", 66.0, MOST_PRICE),
    Column::new("vs normal", 62.0, MOST_RISE),
    Column::new(
        "Best supplied with",
        118.0,
        Cell::Name(|facts, group| good(facts, group.details.least)),
    ),
    Column::new(
        "vs normal",
        widths::VS_NORMAL,
        Cell::Number(|_, group| {
            let (node, good) = group.details.least;
            Some(Measure::PriceOverNormal(node, good))
        }),
    ),
];

const MOST_PRICE: Cell<Markets> = Cell::Number(|_, group| {
    let (node, good) = group.details.most;
    Some(Measure::Price(node, good))
});
const MOST_RISE: Cell<Markets> = Cell::Number(|_, group| {
    let (node, good) = group.details.most;
    Some(Measure::PriceOverNormal(node, good))
});

/// `None` for a group that is traded nowhere, whose ends are any of its markets.
fn place(facts: Facts<'_>, (node, good): Market) -> Option<(String, Subject)> {
    let is_traded = !facts.is_untraded(node, good);
    is_traded.then(|| (facts.node(node).to_owned(), Subject::Market(node, good)))
}

fn good(facts: Facts<'_>, (node, good): Market) -> Option<(String, Subject)> {
    let is_traded = !facts.is_untraded(node, good);
    is_traded.then(|| (facts.good(good).to_owned(), Subject::Market(node, good)))
}

/// The goods in the order of their definitions, wherever they are traded.
pub fn by_good(facts: Facts<'_>, scope: Scope) -> Vec<Markets> {
    let spans = spans::of(facts, scope, Measure::Price, |(_, good)| good.index());
    let groups = spans.iter().map(|span| {
        let (_, good) = span.most.0;
        group(span, facts.good(good), "places", OpenMarkets::Of(good))
    });
    groups.collect()
}

/// The places in the order of the map, with all that is traded there.
pub fn by_place(facts: Facts<'_>, scope: Scope) -> Vec<Markets> {
    let of_place = |(node, _): Market| node.index();
    let spans = spans::of(facts, scope, Measure::PriceOverNormal, of_place);
    let groups = spans.iter().map(|span| {
        let (node, _) = span.most.0;
        group(span, facts.node(node), "goods", OpenMarkets::At(node))
    });
    groups.collect()
}

fn group(span: &Span, title: &str, noun: &str, opens: OpenMarkets) -> Markets {
    Group {
        title: title.to_owned(),
        extent: Extent {
            text: extent(span.short, span.markets, noun),
            amount: span.short as f64,
        },
        opens: Some(opens),
        details: Ends {
            most: span.most.0,
            least: span.least.0,
        },
    }
}

pub fn extent(short: usize, markets: usize, noun: &str) -> String {
    format!("{short} of {markets} {noun}")
}
