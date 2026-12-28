//! What each market has, uses, and expects: the basis for deciding how much to send.

use defs::{Defs, GoodId, IdVec, NodeId};

use super::super::production::explain_output;
use super::super::roster::Roster;
use crate::state::{no_goods, Goods, Shipment, State};

pub(super) struct Outlook {
    /// Units local producers made in the last week.
    made: IdVec<NodeId, Goods>,
    /// Units for sale that this week's buyers left.
    stock: IdVec<NodeId, Goods>,
    /// Units on their way, with the day they arrive.
    incoming: IdVec<NodeId, IdVec<GoodId, Vec<(u64, f64)>>>,
}

impl Outlook {
    pub(super) fn new(state: &State, defs: &Defs, roster: &Roster) -> Self {
        let mut outlook = Self {
            made: state.nodes.owner.iter().map(|_| no_goods(defs)).collect(),
            stock: state.nodes.owner.iter().map(|_| no_goods(defs)).collect(),
            incoming: state
                .nodes
                .owner
                .iter()
                .map(|_| defs.goods.iter().map(|_| Vec::new()).collect())
                .collect(),
        };
        for node in state.nodes.owner.ids() {
            let stock = &mut outlook.stock[node];
            for building in &roster.buildings[node] {
                let run = state.buildings.last_run[*building].as_ref();
                for output in &defs.methods[state.buildings.method[*building]].outputs {
                    let made = run.map_or(0.0, |run| explain_output(defs, run, output.good, None));
                    outlook.made[node][output.good] += made;
                }
                // A building that switched methods may still store its old product.
                for good in defs.goods.ids() {
                    stock[good] += state.buildings.outputs[*building][good];
                }
            }
            for ((good, _), amount) in &state.nodes.depot[node] {
                stock[*good] += amount;
            }
        }
        for shipment in state.in_transit() {
            outlook.expect(shipment);
        }
        outlook
    }

    /// Units that local buyers will not need at the next market.
    pub(super) fn spare(&self, state: &State, node: NodeId, good: GoodId) -> f64 {
        let demand = state.nodes.market[node].demand[good];
        let needed = (demand - self.made[node][good]).max(0.0);
        (self.stock[node][good] - needed).max(0.0)
    }

    /// Units a market can still take at the first clearing after `days`, before its price would
    /// head for less than the `landed` cost of a unit.
    pub(super) fn wanted(
        &self,
        state: &State,
        defs: &Defs,
        (node, good): (NodeId, GoodId),
        landed: f64,
        days: usize,
    ) -> f64 {
        let (made, demand) = (self.made[node][good], state.nodes.market[node].demand[good]);
        // The goods are in time for the last of these clearings. The ones before use up what
        // is there by then.
        let clearings = days.div_ceil(7).max(1) as u64;
        let mut supply = self.stock[node][good] + made;
        for clearing in 1..=clearings {
            let day = state.days_elapsed + 7 * clearing;
            let arrivals = self.incoming[node][good].iter();
            supply += arrivals
                .filter(|(arrives, _)| (day - 6..=day).contains(arrives))
                .map(|(_, amount)| amount)
                .sum::<f64>();
            if clearing < clearings {
                supply = (supply - demand).max(0.0) + made;
            }
        }
        (supply_priced_at(defs, good, demand, landed) - supply).max(0.0)
    }

    pub(super) fn sent(&mut self, shipment: &Shipment) {
        self.stock[shipment.from][shipment.good] -= shipment.amount();
        self.expect(shipment);
    }

    fn expect(&mut self, shipment: &Shipment) {
        let incoming = &mut self.incoming[shipment.to][shipment.good];
        incoming.push((shipment.arrives, shipment.amount()));
    }
}

/// The supply at which a market's target price is `price`: ADR-006 solved for supply, but at
/// most a few weeks of demand.
fn supply_priced_at(defs: &Defs, good: GoodId, demand: f64, price: f64) -> f64 {
    let ratio = (price / defs.goods[good].base_price - 1.0) / defs.economy.market.price_swing;
    let most = demand * defs.economy.freight.stock_weeks;
    if ratio >= 0.0 {
        (demand * (1.0 - ratio)).clamp(0.0, most)
    } else if ratio > -1.0 {
        (demand / (1.0 + ratio)).min(most)
    } else {
        most
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn a_market_is_sent_the_supply_that_keeps_its_price_at_the_landed_cost() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../defs/tests/fixtures/valid");
        let defs = defs::load_defs(&dir).expect("the fixture is valid");
        // Grain costs 20 at base. ADR-006: 20 * (1 + 0.75 * ratio).
        let supply = |price| supply_priced_at(&defs, GoodId(0), 100.0, price);
        let close = |actual: f64, expected: f64| (actual - expected).abs() < 1e-9;
        assert!(close(supply(20.0), 100.0));
        // 40% short: 20 * (1 + 0.75 * (100 - 60) / 100) = 26.
        assert!(close(supply(26.0), 60.0));
        // A quarter too much: 20 * (1 + 0.75 * (100 - 125) / 125) = 17.
        assert!(close(supply(17.0), 125.0));
        // Nothing can bring more than 35. Below 12.5, two weeks of stock are enough.
        assert!(close(supply(36.0), 0.0));
        assert!(close(supply(8.0), 200.0));
        assert!(close(supply(1.0), 200.0));
    }
}
