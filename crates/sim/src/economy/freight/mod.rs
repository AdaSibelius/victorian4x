//! Trade between nodes: goods travel to markets that pay more than they cost to bring there.
//!
//! Nobody buys goods for resale. A shipment belongs to the buildings that made its goods, which
//! pay its freight and tariff in advance and receive the price when a buyer at the destination
//! takes them.

mod booking;
mod flows;
mod links;
mod outlook;
mod passage;
mod routes;
mod trades;

use defs::{Defs, IdVec, LinkId};

use super::finance::{receive, Income};
use super::roster::Roster;
use crate::state::{Shipment, State};

use booking::Desk;
use outlook::Outlook;

pub(crate) use flows::{
    explain_link_load, explain_national_freight_load, explain_net_flow, explain_tariff_revenue,
};
pub(crate) use links::{
    connects, explain_congestion_surcharge, explain_link_capacity, explain_link_cost,
    explain_transit_days, is_port, joined, transit_days,
};

/// Links are filled to these shares of the capacity above `free_load`, one after the other.
/// Between two steps, traffic may turn to a route that has become cheaper.
const STEPS: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

/// Yesterday's traffic makes room, and shipments due today reach their market.
pub(super) fn travel(state: &mut State) {
    let traffic = state.links.traffic.iter_mut();
    for traffic in traffic.chain(state.nodes.berths.iter_mut()) {
        traffic.next_day();
    }
    let today = state.days_elapsed;
    state
        .shipments
        .retain(|shipment| shipment.arrives + 7 > today);
    let arrived: Vec<Shipment> = state
        .shipments
        .iter()
        .filter(|shipment| shipment.arrives == today)
        .cloned()
        .collect();
    for Shipment {
        good, to, cargo, ..
    } in arrived
    {
        for parcel in cargo {
            *state.store_at(to, good, parcel.owner) += parcel.amount;
        }
    }
}

/// Send what the markets left over to where it earns more. The best trades book first.
pub(super) fn dispatch(state: &mut State, defs: &Defs, roster: &Roster) {
    let mut desk = Desk {
        outlook: Outlook::new(state, defs, roster),
        crowded: false,
        earned: state.links.level.iter().map(|_| 0.0).collect(),
        state,
        defs,
        roster,
    };
    let free = defs.economy.freight.free_load;
    for step in STEPS {
        let ceiling = free + (1.0 - free) * step;
        desk.crowded = false;
        // Every booking uses up part of a link, a port, a stock, or a market, so this ends.
        loop {
            let (routes, all_open) = links::open_routes(desk.state, defs, roster, ceiling);
            desk.crowded |= !all_open;
            let mut booked = false;
            for trade in trades::worthwhile(desk.state, defs, &desk.outlook, &routes) {
                booked |= desk.book(&routes, &trade, ceiling);
            }
            if !booked {
                break;
            }
        }
        if !desk.crowded {
            // More room would not bring more trade.
            break;
        }
    }
    let earned = desk.earned;
    pay_carriers(state, defs, roster, &earned);
}

/// The people at both ends of a link work it and share what it earns.
fn pay_carriers(state: &mut State, defs: &Defs, roster: &Roster, earned: &IdVec<LinkId, f64>) {
    for link in earned.ids().filter(|link| earned[*link] > 0.0) {
        let def = &defs.scenario.links[link];
        let people = links::carriers(state, defs, roster, link);
        for node in [def.from, def.to] {
            for pop in &roster.pops[node] {
                let part = earned[link] * state.pops.size[*pop] / people;
                receive(state, node, *pop, part, Income::Freight);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use crate::World;

    /// Tons entering sea lanes and other links in the first ten weeks of the real scenario, when
    /// blockades leave `open` of every sea lane's capacity.
    fn tons_by_sea_and_land(open: f64) -> (f64, f64) {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let defs = Arc::new(defs::load_defs(&data).expect("data/ is valid"));
        let mut world = World::new(defs.clone(), 42);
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
                assert!((world.explain_link_capacity(link, None) - capacity).abs() < 1e-9);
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
