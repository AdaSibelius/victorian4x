//! What each market has, uses, and expects: the basis for deciding how much to send.

use defs::{Defs, GoodId, IdVec, NodeId};

use super::super::market::usual_reserve;
use super::super::production::explain_output;
use super::super::roster::Roster;
use crate::state::{Shipment, State};

pub(super) struct Outlook {
    stock_weeks: f64,
    /// Units local producers made in the last week.
    made: IdVec<GoodId, IdVec<NodeId, f64>>,
    /// Units for sale that this week's buyers left.
    stock: IdVec<GoodId, IdVec<NodeId, f64>>,
    /// Units demanded by local buyers at the last market clearing.
    demand: IdVec<GoodId, IdVec<NodeId, f64>>,
    /// Units on their way, by the number of market days until one can sell them, less one.
    incoming: IdVec<GoodId, IdVec<NodeId, Vec<f64>>>,
    /// Pounds per unit. The same as in the markets, but next to those of other nodes.
    price: IdVec<GoodId, IdVec<NodeId, f64>>,
}

impl Outlook {
    pub(super) fn new(state: &State, defs: &Defs, roster: &Roster) -> Self {
        let zeros = || -> IdVec<GoodId, IdVec<NodeId, f64>> {
            defs.goods
                .ids()
                .map(|_| state.nodes.owner.iter().map(|_| 0.0).collect())
                .collect()
        };
        let mut outlook = Self {
            stock_weeks: defs.economy.freight.stock_weeks,
            made: zeros(),
            stock: zeros(),
            demand: defs
                .goods
                .ids()
                .map(|good| {
                    state
                        .nodes
                        .market
                        .iter()
                        .map(|market| market.demand[good])
                        .collect()
                })
                .collect(),
            incoming: defs
                .goods
                .ids()
                .map(|_| state.nodes.owner.iter().map(|_| Vec::new()).collect())
                .collect(),
            price: defs
                .goods
                .ids()
                .map(|good| {
                    state
                        .nodes
                        .market
                        .iter()
                        .map(|market| market.price[good])
                        .collect()
                })
                .collect(),
        };
        for node in state.nodes.owner.ids() {
            for building in &roster.buildings[node] {
                let run = state.buildings.last_run[*building].as_ref();
                let skill = state.companies.skill_of(*building);
                for output in &defs.methods[state.buildings.method[*building]].outputs {
                    let made = run.map_or(0.0, |run| {
                        explain_output(defs, run, skill, output.good, None)
                    });
                    outlook.made[output.good][node] += made;
                }
                // A building that switched methods may still store its old product.
                for good in defs.goods.ids() {
                    outlook.stock[good][node] += state.buildings.outputs[*building][good];
                }
            }
            for ((good, _), amount) in &state.nodes.depot[node] {
                outlook.stock[*good][node] += amount;
            }
        }
        for shipment in state.in_transit() {
            outlook.expect(state.days_elapsed, shipment);
        }
        outlook
    }

    /// Units that local buyers will not need at the next market.
    pub(super) fn spare(&self, node: NodeId, good: GoodId) -> f64 {
        let demand = self.demand[good][node];
        let needed = (demand - self.made[good][node]).max(0.0);
        (self.stock[good][node] - needed).max(0.0)
    }

    /// Whether a node has enough to spare for a shipment.
    pub(super) fn sends(&self, defs: &Defs, node: NodeId, good: GoodId) -> bool {
        let tons = self.spare(node, good) * defs.goods[good].tons_per_unit;
        tons >= defs.economy.freight.smallest_shipment
    }

    /// True if a market could ever accept imports of `good` at any price or arrival date this week.
    pub(super) fn can_want(&self, node: NodeId, good: GoodId) -> bool {
        let demand = self.demand[good][node];
        demand > 0.0 && self.made[good][node] < demand * self.stock_weeks
    }

    pub(super) fn prices(&self, good: GoodId) -> &IdVec<NodeId, f64> {
        &self.price[good]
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
        let demand = self.demand[good][node];
        let made = self.made[good][node];
        if demand <= 0.0 || made >= demand * self.stock_weeks {
            return 0.0;
        }
        let most = supply_priced_at(defs, good, demand, landed / state.nodes.level[node]);
        if most <= made {
            return 0.0;
        }
        // The goods are in time for the last of these clearings. The ones before use up what
        // is there by then.
        let clearings = days.div_ceil(7).max(1);
        let incoming = &self.incoming[good][node];
        let arriving = |clearing| incoming.get(clearing).copied().unwrap_or_default();
        let mut supply = self.stock[good][node] + made + arriving(0);
        for clearing in 1..clearings {
            supply = (supply - demand).max(0.0) + made + arriving(clearing);
        }
        (most - supply).max(0.0)
    }

    pub(super) fn sent(&mut self, today: u64, shipment: &Shipment) {
        self.stock[shipment.good][shipment.from] -= shipment.amount();
        self.expect(today, shipment);
    }

    fn expect(&mut self, today: u64, shipment: &Shipment) {
        let incoming = &mut self.incoming[shipment.good][shipment.to];
        let days = (shipment.arrives - today) as usize;
        let clearing = days.div_ceil(7).max(1) - 1;
        if incoming.len() <= clearing {
            incoming.resize(clearing + 1, 0.0);
        }
        incoming[clearing] += shipment.amount();
    }
}

/// The most supply at which a market's target price is still `price`, at the price level of 1836:
/// ADR-006 solved for supply, but at most a few weeks of demand. The usual reserve takes nothing off
/// the price (ADR-088), so there is room for it on top.
fn supply_priced_at(defs: &Defs, good: GoodId, demand: f64, price: f64) -> f64 {
    let ratio = (price / defs.goods[good].base_price - 1.0) / defs.economy.market.price_swing;
    let most = demand * defs.economy.freight.stock_weeks;
    if ratio > 0.0 {
        (demand * (1.0 - ratio)).clamp(0.0, most)
    } else if ratio > -1.0 {
        (demand / (1.0 + ratio) + usual_reserve(defs, demand)).min(most)
    } else {
        most
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use defs::BuildingId;

    use super::*;
    use crate::state::Parcel;
    use crate::World;

    const LONDON: NodeId = NodeId(0);
    const WIGAN: NodeId = NodeId(1);
    const WIGAN_MINE: BuildingId = BuildingId(0);
    const COAL: GoodId = GoodId(1);

    fn fixture() -> Arc<Defs> {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../defs/tests/fixtures/valid");
        Arc::new(defs::load_defs(&dir).expect("the fixture is valid"))
    }

    fn assert_close(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-9, "{actual}, not {expected}");
    }

    #[test]
    fn a_market_is_sent_the_supply_that_keeps_its_price_at_the_landed_cost() {
        let defs = fixture();
        // Grain costs 20 at base. ADR-006: 20 * (1 + 0.75 * ratio).
        let supply = |price| supply_priced_at(&defs, GoodId(0), 100.0, price);
        // 40% short: 20 * (1 + 0.75 * (100 - 60) / 100) = 26.
        assert_close(supply(26.0), 60.0);
        // Nothing can bring more than 35.
        assert_close(supply(36.0), 0.0);
        // Half a week in reserve does not lower the price (ADR-088).
        assert_close(supply(20.0), 150.0);
        // Next to that, a quarter too much: 20 * (1 + 0.75 * (100 - 125) / 125) = 17.
        assert_close(supply(17.0), 175.0);
        // Below 12.5, two weeks of stock are enough.
        assert_close(supply(8.0), 200.0);
        assert_close(supply(1.0), 200.0);
    }

    #[test]
    fn the_origin_keeps_what_its_buyers_need_beyond_next_weeks_output() {
        let defs = fixture();
        // Full stores would leave the mine little to do in its first week.
        let mut empty = (*defs).clone();
        empty.economy.freight.stock_weeks = 1.0;
        let mut world = World::new(Arc::new(empty), 42);
        for _ in 0..7 {
            world.tick_day();
        }
        // The mine digs 150 coal a week.
        let state = &mut world.state;
        state.buildings.outputs[WIGAN_MINE][COAL] = 300.0;
        for (demand, spare) in [(100.0, 300.0), (200.0, 250.0), (500.0, 0.0)] {
            state.nodes.market[WIGAN].demand[COAL] = demand;
            let outlook = Outlook::new(state, &defs, &Roster::new(state));
            assert_close(outlook.spare(WIGAN, COAL), spare);
        }
    }

    #[test]
    fn goods_on_their_way_count_at_the_markets_they_are_in_time_for() {
        let defs = fixture();
        // London uses 40 coal a week and has none. At the base price it can take 40, and 20 in reserve.
        let wanted = |arrives_in, amount, days| {
            let mut state = World::new(defs.clone(), 42).state;
            state.nodes.market[LONDON].demand[COAL] = 40.0;
            let owner = WIGAN_MINE;
            state.shipments.push(Shipment {
                good: COAL,
                from: WIGAN,
                to: LONDON,
                departed: 0,
                arrives: arrives_in,
                legs: Vec::new(),
                cargo: vec![Parcel { owner, amount }],
                freight: 0.0,
                duty: None,
            });
            let outlook = Outlook::new(&state, &defs, &Roster::new(&state));
            outlook.wanted(&state, &defs, (LONDON, COAL), 10.0, days)
        };
        // Both are for sale on day 14.
        assert_close(wanted(10, 15.0, 11), 45.0);
        // The first comes too late for the market of day 7.
        assert_close(wanted(10, 15.0, 7), 60.0);
        // The market of day 7 uses up 40 of the first.
        assert_close(wanted(3, 15.0, 11), 60.0);
        assert_close(wanted(3, 50.0, 11), 50.0);
    }
}
