//! What holds in every world at any time, war or not.

use super::*;

/// Every number is finite, and every reference leads to something that is there.
pub fn assert_sound(world: &World) {
    let (state, defs) = (world.state(), world.defs());
    let diplomacy = &state.diplomacy;
    let numbers = (state.countries.treasury.iter())
        .chain(state.buildings.cash.iter())
        .chain(state.pops.wealth.iter())
        .chain(state.pops.size.iter())
        .chain(state.links.open.iter())
        .chain(state.forces.formations.strength.iter())
        .chain(state.forces.formations.readiness.iter())
        .chain(state.nodes.market.iter().flat_map(|m| m.price.iter()));
    assert!(numbers.copied().all(f64::is_finite));
    for (node, occupier) in &diplomacy.occupied {
        let owner = state.nodes.owner[*node].expect("frontiers are not occupied");
        let war = diplomacy
            .role_of(owner)
            .expect("only wars bring occupation");
        let other = diplomacy
            .role_of(*occupier)
            .expect("the occupier fights in it");
        assert!(war.war == other.war && war.side != other.side);
    }
    let formations = &state.forces.formations;
    for id in formations.node.ids() {
        match formations.mission[id] {
            Some(Mission::Front(front)) => assert!(diplomacy.fronts[front].open),
            Some(Mission::SeaLane(lane)) => assert!(defs.scenario.links.get(lane).is_some()),
            None => {}
        }
        let settled = formations.voyage[id].is_none();
        let welcome = state.holder(formations.node[id]) == Some(formations.country[id]);
        assert!(!settled || welcome, "an army stands where it may not be");
    }
    for front in diplomacy.fronts.iter().filter(|front| front.open) {
        let holders = front.ends.map(|node| state.holder(node));
        let roles = holders.map(|holder| holder.and_then(|c| diplomacy.role_of(c)));
        assert!(roles[0] != roles[1] && !roles.contains(&None));
    }
    for (yard, orders) in &state.forces.yards {
        let owner = state.nodes.owner[state.buildings.node[*yard]];
        let client = |design| Some(state.forces.designs.country[design]);
        assert!(orders.iter().all(|order| client(order.design) == owner));
    }
}
