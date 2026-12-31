//! What buyers can pay for.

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
    if orders.is_empty() {
        return;
    }
    let mut payers: Vec<Payer> = orders.iter().map(|order| order.payer).collect();
    payers.sort_unstable();
    payers.dedup();
    debug_assert!(payers.len() <= usize::from(u16::MAX));
    let mut payer_of = Vec::with_capacity(orders.len());
    let mut present_priorities = 0u8;
    for order in orders.iter() {
        let idx = payers.binary_search(&order.payer).expect("payer collected");
        payer_of.push(idx as u16);
        present_priorities |= 1u8 << (order.priority() as u8);
    }
    let mut funds: Vec<f64> = payers
        .iter()
        .map(|&payer| spendable(state, payroll, payer))
        .collect();
    let mut cost = vec![0.0; payers.len()];
    let mut share = vec![1.0; payers.len()];
    for priority in Priority::ORDER {
        if (present_priorities & (1u8 << (priority as u8))) == 0 {
            continue;
        }
        cost.fill(0.0);
        for (order, &p) in orders.iter().zip(&payer_of) {
            if order.priority() == priority {
                let unit = price[order.good] * (1.0 + excise(state, order));
                cost[usize::from(p)] += order.amount * unit;
            }
        }
        for i in 0..payers.len() {
            let spent = cost[i];
            let left = funds[i];
            share[i] = share_affordable(left, spent);
            funds[i] = (left - spent).max(0.0);
        }
        for (order, &p) in orders.iter_mut().zip(&payer_of) {
            if order.priority() == priority {
                order.amount *= share[usize::from(p)];
            }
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
