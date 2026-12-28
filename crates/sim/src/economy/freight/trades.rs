//! Which trades pay, and which of them come first.

use defs::{Defs, GoodId, LinkPriority, NodeId};

use super::links::transit_days;
use super::outlook::Outlook;
use super::routes::Routes;
use crate::state::State;

/// Bringing one good from one market to another.
#[derive(Clone, Copy, Debug)]
pub(super) struct Trade {
    pub(super) good: GoodId,
    pub(super) from: NodeId,
    pub(super) to: NodeId,
    /// Pounds of tariff per unit.
    pub(super) duty: f64,
}

/// Every trade whose spread exceeds freight and tariff, to a market that can take more, in the
/// order they may book: on a link with a priority, other goods come last; apart from that,
/// profit per ton decides.
pub(super) fn worthwhile(
    state: &State,
    defs: &Defs,
    outlook: &Outlook,
    routes: &Routes,
) -> Vec<Trade> {
    let mut trades = Vec::new();
    for good in defs.goods.ids() {
        let tons = defs.goods[good].tons_per_unit;
        for from in state.nodes.owner.ids() {
            if outlook.spare(state, from, good) * tons < defs.economy.freight.smallest_shipment {
                continue;
            }
            for to in state.nodes.owner.ids().filter(|to| *to != from) {
                let Some(freight) = routes.cost(from, to) else {
                    continue;
                };
                let duty = duty_per_unit(state, good, from, to);
                let price = |node: NodeId| state.nodes.market[node].price[good];
                let profit = price(to) - price(from) - freight * tons - duty;
                if profit <= 0.0 {
                    continue;
                }
                let legs = routes.legs(from, to);
                let days = legs.iter().map(|leg| transit_days(defs, leg.link) as usize);
                let landed = price(to) - profit;
                let wanted = outlook.wanted(state, defs, (to, good), landed, days.sum());
                if wanted * tons < defs.economy.freight.smallest_shipment {
                    continue;
                }
                let waits = legs
                    .iter()
                    .any(|leg| !carries_first(defs, state.links.priority[leg.link], good));
                let trade = Trade {
                    good,
                    from,
                    to,
                    duty,
                };
                trades.push((waits, profit / tons, trade));
            }
        }
    }
    // Stable, so equal trades keep the order of their IDs.
    trades.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)));
    trades.into_iter().map(|(_, _, trade)| trade).collect()
}

/// Countries charge tariffs on each other's goods; frontiers neither charge nor pay any.
fn duty_per_unit(state: &State, good: GoodId, from: NodeId, to: NodeId) -> f64 {
    match (state.nodes.owner[from], state.nodes.owner[to]) {
        (Some(partner), Some(importer)) if partner != importer => {
            let rate = state.countries.tariffs[importer][partner][good];
            rate * state.nodes.market[from].price[good]
        }
        _ => 0.0,
    }
}

fn carries_first(defs: &Defs, priority: LinkPriority, good: GoodId) -> bool {
    match priority {
        LinkPriority::Profit => true,
        LinkPriority::Necessities => defs
            .professions
            .iter()
            .any(|profession| profession.basic_needs.iter().any(|need| need.good == good)),
        LinkPriority::Materials => defs
            .methods
            .iter()
            .any(|method| method.inputs.iter().any(|input| input.good == good)),
    }
}
