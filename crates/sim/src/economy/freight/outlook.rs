//! What each market has, uses, and expects: the basis for deciding how much to send.

use std::collections::BTreeMap;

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
    /// The stock and the number of incoming shipments at the start of the round, where bookings
    /// have changed them since.
    before: BTreeMap<(NodeId, GoodId), (f64, usize)>,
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
            before: BTreeMap::new(),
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

    /// Whether a node has enough to spare for a shipment.
    pub(super) fn sends(&self, state: &State, defs: &Defs, node: NodeId, good: GoodId) -> bool {
        let tons = self.spare(state, node, good) * defs.goods[good].tons_per_unit;
        tons >= defs.economy.freight.smallest_shipment
    }

    /// Whether a market could take a shipment that costs at least `landed` a unit, if it sold all
    /// it has and nothing were on its way. If not, [`Self::wanted`] is too little, too.
    pub(super) fn may_want(
        &self,
        state: &State,
        defs: &Defs,
        (node, good): (NodeId, GoodId),
        landed: f64,
    ) -> bool {
        let demand = state.nodes.market[node].demand[good];
        let most = supply_priced_at(defs, good, demand, landed) - self.made[node][good];
        most * defs.goods[good].tons_per_unit >= defs.economy.freight.smallest_shipment
    }

    /// The trades of a round are chosen by what the markets lack at its start.
    pub(super) fn start_round(&mut self) {
        self.before.clear();
    }

    /// Units a market can still take at the first clearing after `days`, before its price would
    /// head for less than the `landed` cost of a unit.
    pub(super) fn wanted(
        &self,
        state: &State,
        defs: &Defs,
        market: (NodeId, GoodId),
        landed: f64,
        days: usize,
    ) -> f64 {
        let (node, good) = market;
        let now = (self.stock[node][good], self.incoming[node][good].len());
        self.wanted_with(now, state, defs, market, landed, days)
    }

    /// The same at the start of the round.
    pub(super) fn wanted_before(
        &self,
        state: &State,
        defs: &Defs,
        market: (NodeId, GoodId),
        landed: f64,
        days: usize,
    ) -> f64 {
        let (node, good) = market;
        let now = (self.stock[node][good], self.incoming[node][good].len());
        let then = self.before.get(&market).copied().unwrap_or(now);
        self.wanted_with(then, state, defs, market, landed, days)
    }

    fn wanted_with(
        &self,
        (stock, shipments): (f64, usize),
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
        let mut supply = stock + made;
        for clearing in 1..=clearings {
            let day = state.days_elapsed + 7 * clearing;
            let arrivals = self.incoming[node][good][..shipments].iter();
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
        for node in [shipment.from, shipment.to] {
            let now = (
                self.stock[node][shipment.good],
                self.incoming[node][shipment.good].len(),
            );
            self.before.entry((node, shipment.good)).or_insert(now);
        }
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
        assert_close(supply(20.0), 100.0);
        // 40% short: 20 * (1 + 0.75 * (100 - 60) / 100) = 26.
        assert_close(supply(26.0), 60.0);
        // A quarter too much: 20 * (1 + 0.75 * (100 - 125) / 125) = 17.
        assert_close(supply(17.0), 125.0);
        // Nothing can bring more than 35. Below 12.5, two weeks of stock are enough.
        assert_close(supply(36.0), 0.0);
        assert_close(supply(8.0), 200.0);
        assert_close(supply(1.0), 200.0);
    }

    #[test]
    fn the_origin_keeps_what_its_buyers_need_beyond_next_weeks_output() {
        let defs = fixture();
        let mut world = World::new(defs.clone(), 42);
        for _ in 0..7 {
            world.tick_day();
        }
        // The mine digs 150 coal a week.
        let state = &mut world.state;
        state.buildings.outputs[WIGAN_MINE][COAL] = 300.0;
        for (demand, spare) in [(100.0, 300.0), (200.0, 250.0), (500.0, 0.0)] {
            state.nodes.market[WIGAN].demand[COAL] = demand;
            let outlook = Outlook::new(state, &defs, &Roster::new(state));
            assert_close(outlook.spare(state, WIGAN, COAL), spare);
        }
    }

    #[test]
    fn goods_on_their_way_count_at_the_markets_they_are_in_time_for() {
        let defs = fixture();
        // London uses 40 coal a week and has none. At the base price it can take 40.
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
        assert_close(wanted(10, 15.0, 11), 25.0);
        // The first comes too late for the market of day 7.
        assert_close(wanted(10, 15.0, 7), 40.0);
        // The market of day 7 uses up 40 of the first.
        assert_close(wanted(3, 15.0, 11), 40.0);
        assert_close(wanted(3, 50.0, 11), 30.0);
    }
}
