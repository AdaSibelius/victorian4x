//! What the shipments of the last seven days add up to.

use std::collections::BTreeMap;

use defs::{Cause, CountryId, Defs, GoodId, LinkId, NodeId, Term};

use super::links;
use crate::explain::Sum;
use crate::state::State;

/// Whether `day` is today or one of the six days before.
fn this_week(state: &State, day: u64) -> bool {
    day <= state.days_elapsed && day + 7 > state.days_elapsed
}

/// Units of `good` that arrived at a node in the last seven days, less those sent away.
pub(crate) fn explain_net_flow(
    state: &State,
    node: NodeId,
    good: GoodId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let (mut arrived, mut sent) = (BTreeMap::new(), BTreeMap::new());
    for shipment in state.shipments.iter().filter(|s| s.good == good) {
        if shipment.to == node && this_week(state, shipment.arrives) {
            *arrived.entry(shipment.from).or_insert(0.0) += shipment.amount();
        }
        if shipment.from == node && this_week(state, shipment.departed) {
            *sent.entry(shipment.to).or_insert(0.0) += shipment.amount();
        }
    }
    let mut sum = Sum::new(out);
    for (from, amount) in arrived {
        sum.add(Cause::ArrivedFrom(from), amount);
    }
    for (to, amount) in sent {
        sum.add(Cause::SentTo(to), -amount);
    }
    sum.total()
}

/// Pounds of tariffs a country received in the last weekly settlement.
pub(crate) fn explain_tariff_revenue(
    state: &State,
    country: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut revenue = BTreeMap::new();
    for shipment in &state.shipments {
        // Goods leave on market days only, so a week holds one settlement.
        let Some(duty) = shipment
            .duty
            .filter(|_| this_week(state, shipment.departed))
        else {
            continue;
        };
        if duty.importer == country {
            *revenue.entry((duty.partner, shipment.good)).or_insert(0.0) += duty.pounds;
        }
    }
    let mut sum = Sum::new(out);
    for ((partner, good), pounds) in revenue {
        sum.add(Cause::TariffOn { partner, good }, pounds);
    }
    sum.total()
}

/// Share of a link's capacity used by the cargo that entered it in the last seven days.
pub(crate) fn explain_link_load(
    defs: &Defs,
    state: &State,
    link: LinkId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut tons = BTreeMap::new();
    for shipment in &state.shipments {
        let legs = shipment.legs.iter().filter(|leg| leg.link == link);
        for _ in legs.filter(|leg| this_week(state, leg.enters)) {
            *tons.entry(shipment.good).or_insert(0.0) +=
                shipment.amount() * defs.goods[shipment.good].tons_per_unit;
        }
    }
    let capacity = links::explain_link_capacity(defs, state, link, None);
    let mut sum = Sum::new(out);
    for (good, tons) in tons {
        sum.add(Cause::Cargo(good), links::load(tons, capacity));
    }
    sum.total()
}

/// The total of [`explain_link_load`], without a look at every shipment.
pub(crate) fn link_load(defs: &Defs, state: &State, link: LinkId) -> f64 {
    let tons = state.links.traffic[link].this_week();
    if tons > 0.0 {
        links::load(tons, links::explain_link_capacity(defs, state, link, None))
    } else {
        0.0
    }
}

/// Capacity-weighted load across links touching a country's nodes, by link.
pub(crate) fn explain_national_freight_load(
    defs: &Defs,
    state: &State,
    country: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let touching: Vec<(LinkId, f64)> = state
        .links
        .level
        .ids()
        .filter_map(|link| {
            let def = &defs.scenario.links[link];
            let ours = state.nodes.owner[def.from] == Some(country)
                || state.nodes.owner[def.to] == Some(country);
            ours.then(|| (link, links::explain_link_capacity(defs, state, link, None)))
        })
        .collect();
    let total_capacity: f64 = touching.iter().map(|(_, cap)| *cap).sum();
    let mut sum = Sum::new(out);
    if total_capacity > 0.0 {
        for (link, capacity) in touching {
            let load = link_load(defs, state, link);
            let share = capacity * load / total_capacity;
            if share > 0.0 {
                sum.add(Cause::Link(link), share);
            }
        }
    }
    sum.total()
}
