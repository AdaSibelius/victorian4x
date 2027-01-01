//! What states and banks do with money (ADR-061 to ADR-063), observed through a running world.

mod automation;
mod bank;
mod bonds;
mod spending;
mod starting_budgets;
mod starting_debts;
mod taxes;

use defs::{CountryId, Defs, NodeId, PopId, Posting, Rate, StartPop, WorldCommand};
use sim::World;

use crate::common::{run, BRITAIN};
use crate::explain::assert_explained;
use crate::setup::*;

const FRANCE: CountryId = CountryId(1);
const PARIS: NodeId = NodeId(2);
const LONDON_CLERKS: PopId = PopId(0);

fn order(world: &mut World, command: WorldCommand) {
    assert_eq!(world.submit(command), Ok(()), "{command:?}");
}

fn set_rate(world: &mut World, rate: Rate, thousandths: i16) {
    let country = BRITAIN;
    order(
        world,
        WorldCommand::SetRate {
            country,
            rate,
            thousandths,
        },
    );
}

/// Pounds that Britain posted in the last week, after a look at the terms behind them.
fn posted(world: &World, posting: Posting) -> f64 {
    let pounds = world.state().countries.ledger[BRITAIN].posted[posting as usize];
    assert_explained(pounds, |out| world.explain_posting(BRITAIN, posting, out));
    pounds
}

/// Nobody pays taxes, is born, dies, or moves, and prices stay at their base.
fn still(change: impl FnOnce(&mut Defs)) -> World {
    world(|defs| {
        defs.budget.rates.income_tax.start = 0.0;
        defs.economy.market.price_swing = 0.0;
        let rules = &mut defs.economy.population;
        rules.births_per_year = 0.0;
        rules.deaths_per_year = 0.0;
        rules.hunger_deaths_per_year = 0.0;
        rules.migration_per_month = 0.0;
        change(defs);
    })
}
