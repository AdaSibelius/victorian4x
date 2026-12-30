//! What buyers can pay for.

use std::collections::BTreeMap;

use super::super::labor::{state_funds, Payroll};
use super::super::taxes::excise;
use super::{Order, Payer, Priority};
use crate::state::{Goods, State};

/// Cut orders to what their payers can afford at `price` and with the excise on top of it. Payers serve their own orders by
/// priority, and orders of one priority shrink by the same share.
pub(in crate::economy) fn limit_to_funds(
    orders: &mut [Order],
    price: &Goods,
    state: &State,
    payroll: &Payroll,
) {
    let mut funds = BTreeMap::new();
    for priority in Priority::ORDER {
        let mut cost = BTreeMap::new();
        for order in orders.iter().filter(|order| order.priority() == priority) {
            let price = price[order.good] * (1.0 + excise(state, order));
            *cost.entry(order.payer).or_insert(0.0) += order.amount * price;
        }
        for (payer, cost) in &mut cost {
            let funds = funds
                .entry(*payer)
                .or_insert_with(|| spendable(state, payroll, *payer));
            let share = share_affordable(*funds, *cost);
            *funds = (*funds - *cost).max(0.0);
            *cost = share;
        }
        for order in orders
            .iter_mut()
            .filter(|order| order.priority() == priority)
        {
            order.amount *= cost[&order.payer];
        }
    }
}

fn spendable(state: &State, payroll: &Payroll, payer: Payer) -> f64 {
    match payer {
        Payer::Pop(pop) => state.pops.wealth[pop],
        Payer::Building(building) => state.buildings.cash[building] - payroll.due[building],
        Payer::State(country) => state_funds(state, country, payroll),
        Payer::Company(company) => state.companies.cash[company],
        Payer::Site(node) => {
            let project = state.nodes.projects[node].first();
            project.and_then(|project| project.purse).unwrap_or(0.0)
        }
    }
}

pub(super) fn share_affordable(funds: f64, cost: f64) -> f64 {
    let funds = funds.max(0.0);
    if cost > funds {
        funds / cost
    } else {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_buyer_whose_purse_rounding_left_just_below_zero_buys_nothing() {
        // Wanting nothing costs nothing, whatever the purse holds.
        assert_eq!(share_affordable(-1e-13, 0.0), 1.0);
        assert_eq!(share_affordable(-1e-13, 5.0), 0.0);
        assert_eq!(share_affordable(2.0, 5.0), 0.4);
        assert_eq!(share_affordable(5.0, 5.0), 1.0);
    }
}
