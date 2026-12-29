//! What links and ports can carry, and at what price.

use defs::{Cause, CountryId, Defs, FreightRules, IdVec, LinkId, NodeId, Term};

use super::super::roster::Roster;
use crate::explain::Sum;
use crate::state::State;

/// Tons per week.
pub(crate) fn explain_link_capacity(
    defs: &Defs,
    state: &State,
    link: LinkId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mode = &defs.link_modes[defs.scenario.links[link].mode];
    let mut sum = Sum::new(out);
    sum.add(
        Cause::LinkLevels,
        f64::from(state.links.level[link]) * mode.capacity_per_level,
    );
    if mode.sea {
        sum.scale(Cause::Blockade, state.links.open[link]);
    }
    sum.total()
}

/// Pounds per ton over the whole length of a link, at this week's load.
pub(crate) fn explain_link_cost(
    defs: &Defs,
    state: &State,
    link: LinkId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    cost_at(defs, link, load_now(defs, state, link), out)
}

/// ADR-006: above 90% load, `cost * (1.0 + 2.0 * (load - 0.9) / 0.1)`.
pub(super) fn cost_at(defs: &Defs, link: LinkId, load: f64, out: Option<&mut Vec<Term>>) -> f64 {
    let mut sum = Sum::new(out);
    sum.add(Cause::Distance, normal_cost(defs, link));
    let surcharge = surcharge(&defs.economy.freight, load);
    sum.scale(Cause::Congestion, 1.0 + surcharge);
    sum.total()
}

/// The part of [`explain_link_cost`] that is due to a load above 90%.
pub(crate) fn explain_congestion_surcharge(
    defs: &Defs,
    state: &State,
    link: LinkId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut sum = Sum::new(out);
    sum.add(Cause::Distance, normal_cost(defs, link));
    let surcharge = surcharge(&defs.economy.freight, load_now(defs, state, link));
    sum.scale(Cause::Congestion, surcharge);
    sum.total()
}

fn normal_cost(defs: &Defs, link: LinkId) -> f64 {
    let def = &defs.scenario.links[link];
    def.distance_km * defs.link_modes[def.mode].cost_per_ton_km
}

/// Share of the normal cost added at `load`.
fn surcharge(rules: &FreightRules, load: f64) -> f64 {
    let above = (load - rules.free_load).max(0.0);
    rules.full_surcharge * above / (1.0 - rules.free_load)
}

/// The total of [`super::explain_link_load`], without a look at every shipment. A link without
/// traffic is empty, even if it could not carry anything.
pub(crate) fn link_load(defs: &Defs, state: &State, link: LinkId) -> f64 {
    if state.links.traffic[link].this_week() > 0.0 {
        load_now(defs, state, link)
    } else {
        0.0
    }
}

/// What the next ton finds on a link.
fn load_now(defs: &Defs, state: &State, link: LinkId) -> f64 {
    let capacity = explain_link_capacity(defs, state, link, None);
    load(state.links.traffic[link].this_week(), capacity)
}

/// Share of the capacity. A link that cannot carry anything counts as full.
pub(super) fn load(tons: f64, capacity: f64) -> f64 {
    if capacity > 0.0 {
        tons / capacity
    } else {
        1.0
    }
}

pub(crate) fn transit_days(defs: &Defs, link: LinkId) -> u32 {
    // Rounding undoes the split into terms. Distance and speed are positive, so this is at least
    // one day.
    explain_transit_days(defs, link, None).round() as u32
}

pub(crate) fn explain_transit_days(defs: &Defs, link: LinkId, out: Option<&mut Vec<Term>>) -> f64 {
    let def = &defs.scenario.links[link];
    let days = def.distance_km / defs.link_modes[def.mode].km_per_day;
    let mut sum = Sum::new(out);
    sum.add(Cause::Distance, days);
    sum.add(Cause::WholeDays, days.ceil() - days);
    sum.total()
}

/// Tons per week that ships can load and land at a node. Ports count by their level, whether
/// or not they are staffed: goods must reach a port that lacks them.
pub(super) fn berth_capacity(defs: &Defs, state: &State, roster: &Roster, node: NodeId) -> f64 {
    let of_type = |building_type| {
        let mut berths = defs.economy.freight.berths.iter();
        berths
            .find(|berths| berths.building == building_type)
            .map_or(0.0, |berths| berths.tons_per_level)
    };
    let tons = roster.buildings[node].iter().map(|building| {
        f64::from(state.buildings.level[*building])
            * of_type(state.buildings.building_type[*building])
    });
    tons.sum()
}

/// Whether ships can use a link: it is on land, or has a port at both ends.
pub(super) fn has_ports(defs: &Defs, state: &State, roster: &Roster, link: LinkId) -> bool {
    let def = &defs.scenario.links[link];
    let port = |node| berth_capacity(defs, state, roster, node) > 0.0;
    !defs.link_modes[def.mode].sea || (port(def.from) && port(def.to))
}

/// Whether ships can call at each node.
pub(crate) fn ports(defs: &Defs, state: &State, roster: &Roster) -> IdVec<NodeId, bool> {
    let nodes = state.nodes.owner.ids();
    nodes
        .map(|node| berth_capacity(defs, state, roster, node) > 0.0)
        .collect()
}

/// Whether ships can call at a node.
pub(crate) fn is_port(defs: &Defs, state: &State, node: NodeId) -> bool {
    berth_capacity(defs, state, &Roster::new(state), node) > 0.0
}

/// Links that can be used now, and whether they are sea lanes.
pub(crate) fn joined(defs: &Defs, state: &State) -> Vec<(LinkId, bool)> {
    let roster = Roster::new(state);
    let links = state.links.level.ids();
    links
        .filter(|link| has_ports(defs, state, &roster, *link))
        .map(|link| (link, defs.link_modes[defs.scenario.links[link].mode].sea))
        .collect()
}

/// Whether goods can go straight from a node that `country` owns to `node`.
pub(crate) fn connects(defs: &Defs, state: &State, country: CountryId, node: NodeId) -> bool {
    let roster = Roster::new(state);
    let owns = |node| state.governor(node) == Some(country);
    state.links.level.ids().any(|link| {
        let def = &defs.scenario.links[link];
        let ours = (def.to == node && owns(def.from)) || (def.from == node && owns(def.to));
        ours && has_ports(defs, state, &roster, link)
    })
}

/// Free people living at the ends of a link. They work it, so without any it carries nothing.
pub(super) fn carriers(state: &State, defs: &Defs, roster: &Roster, link: LinkId) -> f64 {
    let def = &defs.scenario.links[link];
    let pops = [def.from, def.to].map(|node| &roster.pops[node]);
    let free = pops.into_iter().flatten();
    let free = free.filter(|pop| !state.pops.enslaved[**pop]);
    free.map(|pop| state.pops.size[*pop]).sum()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn the_surcharge_starts_above_ninety_percent_and_triples_the_cost_of_a_full_link() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let defs = defs::load_defs(&data).expect("data/ is valid");
        let link = LinkId(0);
        let normal = cost_at(&defs, link, 0.0, None);
        // ADR-006: 1 + 2 * (load - 0.9) / 0.1.
        for (load, factor) in [(0.5, 1.0), (0.9, 1.0), (0.91, 1.2), (0.95, 2.0), (1.0, 3.0)] {
            let mut terms = Vec::new();
            let cost = cost_at(&defs, link, load, Some(&mut terms));
            assert!((cost - normal * factor).abs() < 1e-9, "{load}: {cost}");
            let sum: f64 = terms.iter().map(|term| term.amount).sum();
            assert!((sum - cost).abs() < 0.01, "{load}: {terms:?}");
        }
    }
}
