//! Trade between nodes: goods travel to markets that pay more than they cost to bring there.
//!
//! Nobody buys goods for resale. A shipment belongs to the buildings that made its goods, which
//! pay its freight and tariff in advance and receive the price when a buyer at the destination
//! takes them.

mod booking;
mod calls;
mod exchange;
mod flows;
mod frontier;
mod links;
mod network;
mod outlook;
mod passage;
mod search;
mod standing;
mod suppliers;
mod terms;
mod trades;
#[cfg(test)]
mod trials;

use defs::{Defs, IdVec, LinkId};

use super::roster::Roster;
use crate::state::State;

use booking::Desk;
use exchange::Exchange;
use outlook::Outlook;

pub(crate) use flows::{
    explain_link_load, explain_national_freight_load, explain_net_flow, explain_tariff_revenue,
    Flows,
};
pub(crate) use links::{
    connects, explain_congestion_surcharge, explain_link_capacity, explain_link_cost,
    explain_transit_days, is_port, joined, link_load, ports, transit_days,
};

/// Links are filled to `free_load` first, and then to these shares of what is above it. Between two
/// steps, traffic may turn to a route that has become cheaper.
const STEPS: [f64; 4] = [0.25, 0.5, 0.75, 1.0];

/// Yesterday's traffic makes room, and shipments due today reach their market.
pub(super) fn travel(state: &mut State) {
    let traffic = state.links.traffic.iter_mut();
    for traffic in traffic.chain(state.nodes.berths.iter_mut()) {
        traffic.next_day();
    }
    let today = state.days_elapsed;
    let shipments = std::mem::take(&mut state.shipments);
    for shipment in shipments.arriving(today) {
        for parcel in &shipment.cargo {
            *state.store_at(shipment.to, shipment.good, parcel.owner) += parcel.amount;
        }
    }
    state.shipments = shipments;
}

/// What a link carried and took in during a week.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Takings {
    pub(super) tons: f64,
    /// Pounds, without dues and without what a full link charges on top.
    pub(super) fares: f64,
    pub(super) surcharges: f64,
}

/// Send what the markets left over to where it earns more. The best trades book first. Returns what
/// each link took in.
pub(super) fn dispatch(state: &mut State, defs: &Defs, roster: &Roster) -> IdVec<LinkId, Takings> {
    // What arrived in the last seven days still counts as this week's trade. The rest is dropped
    // only once a week, because the list can be long.
    let today = state.days_elapsed;
    state
        .shipments
        .retain(|shipment| shipment.arrives + 7 > today);
    let mut desk = Desk {
        outlook: Outlook::new(state, defs, roster),
        takings: state
            .links
            .level
            .iter()
            .map(|_| Takings::default())
            .collect(),
        passage: passage::Passage::default(),
        state,
        defs,
        roster,
    };
    let free = defs.economy.freight.free_load;
    let mut exchange = Exchange::new(&desk, free);
    exchange.trade(&mut desk, free);
    for step in STEPS {
        let ceiling = free + (1.0 - free) * step;
        exchange.raise(&desk, ceiling);
        exchange.trade(&mut desk, ceiling);
    }
    desk.takings
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use defs::{Defs, GoodId, LinkId, NodeId};

    use crate::World;

    const SEED: u64 = 42;

    fn shipped_defs() -> Defs {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/north_atlantic");
        defs::load_defs(&data).expect("data/ is valid")
    }

    fn shipped_world() -> World {
        World::new(Arc::new(shipped_defs()), SEED)
    }

    /// Goods, origin, and destination of what left in the next `weeks`, with the links it took.
    fn trades(world: &mut World, weeks: u64) -> Vec<(GoodId, NodeId, NodeId, Vec<LinkId>)> {
        let since = world.state.days_elapsed;
        for _ in 0..7 * weeks {
            world.tick_day();
        }
        let left = world.state.shipments.iter();
        left.filter(|shipment| shipment.departed > since)
            .map(|shipment| {
                let links = shipment.legs.iter().map(|leg| leg.link).collect();
                (shipment.good, shipment.from, shipment.to, links)
            })
            .collect()
    }

    #[test]
    fn a_blockade_turns_trade_onto_other_ways_until_it_ends() {
        let mut world = shipped_world();
        trades(&mut world, 20);
        let mut calm = world.clone();
        let before = trades(&mut calm, 4);
        let uses = |lane: LinkId, trade: &(_, _, _, Vec<LinkId>)| trade.3.contains(&lane);
        let sea = |link: &LinkId| world.defs.link_modes[world.defs.scenario.links[*link].mode].sea;
        let lanes: Vec<LinkId> = world.state.links.level.ids().filter(sea).collect();
        // Which lane has a detour that is worth its price depends on the season, so each has its turn.
        let mut turned = 0;
        for &lane in lanes
            .iter()
            .filter(|lane| world.state.links.open[**lane] > 0.0)
        {
            let mut world = world.clone();
            let open = std::mem::replace(&mut world.state.links.open[lane], 0.0);
            let during = trades(&mut world, 4);
            assert!(!during.iter().any(|trade| uses(lane, trade)), "{lane:?}");
            let same = |a: &(_, _, _, _), b: &(_, _, _, _)| (a.0, a.1, a.2) == (b.0, b.1, b.2);
            let cut: Vec<_> = before.iter().filter(|trade| uses(lane, trade)).collect();
            let again = |trade: &&_| cut.iter().any(|before| same(before, trade));
            turned += during.iter().filter(again).count();
            world.state.links.open[lane] = open;
            let after = trades(&mut world, 4);
            assert!(
                cut.is_empty() || after.iter().any(|trade| uses(lane, trade)),
                "{lane:?}"
            );
        }
        assert!(turned > 0, "nothing found another way");
    }

    #[test]
    fn a_higher_level_makes_room_for_the_next_dispatch() {
        let mut defs = shipped_defs();
        for mode in &mut *defs.link_modes {
            mode.capacity_per_level /= 30.0;
        }
        let mut world = World::new(Arc::new(defs), SEED);
        trades(&mut world, 20);
        let tons = |world: &World, link: LinkId| world.state.links.traffic[link].this_week();
        // The materials for one building fill a link for a single week, so it has to stay full.
        let mut narrow = world.clone();
        trades(&mut narrow, 1);
        let is_full = |world: &World, link: LinkId| {
            tons(world, link) > 0.99 * world.explain_link_capacity(link, None)
        };
        let mut links = world.state.links.level.ids();
        let full = links.find(|link| is_full(&world, *link) && is_full(&narrow, *link));
        let full = full.expect("a thirtieth of the capacity is too little somewhere");
        world.state.links.level[full] += 1;
        trades(&mut world, 1);
        let [wide, narrow] = [&world, &narrow].map(|world| tons(world, full));
        assert!(wide > 1.01 * narrow, "{wide} instead of {narrow}");
    }

    #[test]
    fn a_lane_closed_behind_several_goods_is_full_once() {
        let mut world = shipped_world();
        trades(&mut world, 20);
        let goods = |lane: LinkId| {
            let mut terms = Vec::new();
            world.explain_link_load(lane, Some(&mut terms));
            terms.len()
        };
        let sea = |link: &LinkId| world.defs.link_modes[world.defs.scenario.links[*link].mode].sea;
        let mut lanes = world.state.links.level.ids().filter(sea);
        let lane = lanes.find(|lane| goods(*lane) > 1);
        let lane = lane.expect("some lane carries more than one good");
        world.state.links.open[lane] = 0.0;
        let mut terms = Vec::new();
        let load = world.explain_link_load(lane, Some(&mut terms));
        assert!((load - 1.0).abs() < 1e-9, "{load}");
        assert!(terms.len() > 1 && terms.iter().all(|term| term.amount > 0.0));
    }

    /// Tons entering sea lanes and other links in the first ten weeks of the real scenario, when
    /// blockades leave `open` of every sea lane's capacity.
    fn tons_by_sea_and_land(open: f64) -> (f64, f64) {
        let mut world = shipped_world();
        let defs = world.defs.clone();
        for link in &mut *world.state.links.open {
            *link = open;
        }
        let (mut sea, mut land) = (0.0, 0.0);
        for day in 1..=70 {
            world.tick_day();
            for link in world.state.links.level.ids() {
                let mode = &defs.link_modes[defs.scenario.links[link].mode];
                let tons = world.state.links.traffic[link].this_week();
                let levels = f64::from(world.state.links.level[link]);
                let capacity = levels * mode.capacity_per_level * if mode.sea { open } else { 1.0 };
                assert!(tons <= capacity + 1e-9, "day {day}: {tons} of {capacity}");
                // What the state of repair takes away is less than half.
                let usable = world.explain_link_capacity(link, None);
                assert!(usable <= capacity + 1e-9 && usable >= capacity / 2.0 - 1e-9);
                if day % 7 == 0 {
                    *(if mode.sea { &mut sea } else { &mut land }) += tons;
                }
            }
        }
        (sea, land)
    }

    #[test]
    fn a_blockade_cuts_the_capacity_of_sea_lanes_only() {
        let (sea, land) = tons_by_sea_and_land(1.0);
        assert!(sea > 100.0 && land > 100.0, "{sea} by sea, {land} by land");
        let (squeezed, _) = tons_by_sea_and_land(0.02);
        assert!(squeezed > 0.0 && squeezed < sea, "{squeezed} of {sea}");
        let (blocked, land) = tons_by_sea_and_land(0.0);
        assert_eq!(blocked, 0.0);
        assert!(land > 100.0, "{land}");
    }
}
