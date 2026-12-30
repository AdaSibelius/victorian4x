//! How countries stand to each other, as rows for the UI: treaties, wars, fronts, and colonies.

use std::collections::BTreeMap;

use defs::{
    CountryId, FrontId, FrontRow, IdVec, NodeId, SideRow, TreatyId, TreatyRow, WarId, WarRow,
};
use sim::World;

pub(crate) fn treaties(world: &World) -> IdVec<TreatyId, TreatyRow> {
    let treaties = world.state().diplomacy.treaties.iter();
    treaties
        .map(|treaty| TreatyRow {
            terms: treaty.terms,
            countries: treaty.countries,
            phase: treaty.phase,
        })
        .collect()
}

pub(crate) fn wars(world: &World) -> IdVec<WarId, WarRow> {
    let side = |side: &sim::Side| SideRow {
        members: side.members.clone(),
        claims: side.claims.clone(),
        called: side.called.iter().copied().collect(),
        offer: side.offer,
    };
    let wars = world.state().diplomacy.wars.iter();
    wars.map(|war| WarRow {
        sides: [side(&war.sides[0]), side(&war.sides[1])],
        phase: war.phase,
        asked: war
            .deal
            .iter()
            .flat_map(|deal| deal.waiting.iter().copied())
            .collect(),
    })
    .collect()
}

pub(crate) fn fronts(world: &World) -> IdVec<FrontId, FrontRow> {
    let fronts = world.state().diplomacy.fronts.iter();
    fronts
        .map(|front| FrontRow {
            war: front.war,
            link: front.link,
            ends: front.ends,
            open: front.open,
        })
        .collect()
}

pub(crate) fn colonies(world: &World) -> BTreeMap<NodeId, CountryId> {
    let colonies = &world.state().nodes.colony;
    let under_way = |node| colonies[node].as_ref().map(|colony| (node, colony.country));
    colonies.ids().filter_map(under_way).collect()
}
