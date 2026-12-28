//! Node visual encoding for all 6 schematic map lenses.
//!
//! Every numeric value comes directly from [`Facts::value`] on an existing [`Measure`].

use defs::{GoodId, Measure, NodeId};
use egui::Color32;

use super::colors::{country_color, price_color, shortage_color, sol_color, TIGHT_THRESHOLD};
pub use super::link_lenses::{link_visual, LinkVisual, StrokeKind};
use crate::facts::numbers::rounded;
use crate::facts::Facts;
use crate::selection::{Selection, Subject};
use crate::shell::MapLens;

#[derive(Clone, Debug)]
pub struct NodeVisual {
    pub fill: Color32,
    pub ring: Color32,
    pub badge: Option<String>,
    pub click_target: Selection,
    pub tooltip_measure: Option<Measure>,
    pub tooltip_note: Option<String>,
    pub is_frontier: bool,
    pub is_capital: bool,
}

#[derive(Clone, Copy)]
struct NodeMeta {
    node: NodeId,
    owner_color: Color32,
    is_frontier: bool,
    is_capital: bool,
}

impl NodeMeta {
    fn visual(
        self,
        fill: Color32,
        ring: Color32,
        badge: Option<String>,
        click_target: impl Into<Selection>,
        tooltip_measure: Option<Measure>,
        tooltip_note: Option<String>,
    ) -> NodeVisual {
        NodeVisual {
            fill,
            ring,
            badge,
            click_target: click_target.into(),
            tooltip_measure,
            tooltip_note,
            is_frontier: self.is_frontier,
            is_capital: self.is_capital,
        }
    }

    fn neutral(self, note: &str) -> NodeVisual {
        self.visual(
            Color32::from_rgb(66, 74, 86),
            self.owner_color,
            None,
            Subject::Node(self.node),
            None,
            Some(note.to_owned()),
        )
    }
}

/// Resolve the active good for [`MapLens::Price`], falling back to the first defined good.
pub fn active_price_good(facts: Facts<'_>, chosen: Option<GoodId>) -> Option<GoodId> {
    chosen
        .filter(|id| (id.0 as usize) < facts.defs.goods.len())
        .or_else(|| facts.defs.goods.ids().next())
}

/// Peak `PriceOverBase` good at `node`, if any finite market figure exists.
pub fn worst_shortage(facts: Facts<'_>, node: NodeId) -> Option<(GoodId, f64)> {
    facts
        .defs
        .goods
        .ids()
        .filter_map(|good| {
            let val = facts.value(Measure::PriceOverBase(node, good))?;
            val.is_finite().then_some((good, val))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
}

/// Evaluate node styling and click target for the active lens.
pub fn node_visual(
    facts: Facts<'_>,
    lens: MapLens,
    price_good: Option<GoodId>,
    node: NodeId,
) -> NodeVisual {
    let owner = facts.snapshot.owners[node];
    let meta = NodeMeta {
        node,
        owner_color: country_color(owner),
        is_frontier: owner.is_none(),
        is_capital: owner.is_some_and(|c| facts.defs.scenario.countries[c].capital == node),
    };
    match lens {
        MapLens::Political => {
            let ring = if meta.is_capital {
                Color32::from_rgb(245, 224, 150)
            } else {
                Color32::from_rgb(220, 228, 238)
            };
            meta.visual(
                meta.owner_color,
                ring,
                meta.is_frontier.then(|| "Frontier".to_owned()),
                Subject::Node(node),
                Some(Measure::NodeStandardOfLiving(node)),
                None,
            )
        }
        MapLens::Price => price_node(facts, price_good, meta),
        MapLens::Shortage => shortage_node(facts, meta),
        MapLens::FreightLoad => {
            let has_port = node_has_building(facts, node, "port");
            meta.visual(
                Color32::from_rgb(56, 66, 80),
                meta.owner_color,
                has_port.then(|| "Port".to_owned()),
                Subject::Node(node),
                None,
                has_port.then(|| "Commercial port".to_owned()),
            )
        }
        MapLens::StandardOfLiving => sol_node(facts, meta),
        MapLens::Military => military_node(facts, meta),
    }
}

fn price_node(facts: Facts<'_>, price_good: Option<GoodId>, meta: NodeMeta) -> NodeVisual {
    let Some(good) = active_price_good(facts, price_good) else {
        return meta.neutral("No goods");
    };
    let (price, over) = (
        Measure::Price(meta.node, good),
        Measure::PriceOverBase(meta.node, good),
    );
    let (Some(price_val), Some(over_val)) = (facts.value(price), facts.value(over)) else {
        return meta.neutral("No market");
    };
    let badge = format!(
        "{} ({})",
        rounded(price, price_val),
        rounded(over, over_val)
    );
    meta.visual(
        price_color(over_val),
        meta.owner_color,
        Some(badge),
        price,
        Some(price),
        Some(format!("vs base {}", rounded(over, over_val))),
    )
}

fn shortage_node(facts: Facts<'_>, meta: NodeMeta) -> NodeVisual {
    let Some((good, over_val)) = worst_shortage(facts, meta.node) else {
        return meta.neutral("No market");
    };
    let measure = Measure::PriceOverBase(meta.node, good);
    let badge = (over_val >= TIGHT_THRESHOLD)
        .then(|| format!("{} {}", facts.good(good), rounded(measure, over_val)));
    meta.visual(
        shortage_color(over_val),
        meta.owner_color,
        badge,
        measure,
        Some(measure),
        Some(format!("Peak scarcity: {}", facts.good(good))),
    )
}

fn sol_node(facts: Facts<'_>, meta: NodeMeta) -> NodeVisual {
    let measure = Measure::NodeStandardOfLiving(meta.node);
    let has_pops = facts
        .snapshot
        .pops
        .ids()
        .any(|pop| facts.snapshot.pops[pop].node == meta.node);
    let Some(sol) = facts.value(measure).filter(|_| has_pops) else {
        return meta.neutral("Uninhabited");
    };
    meta.visual(
        sol_color(sol),
        meta.owner_color,
        Some(rounded(measure, sol)),
        measure,
        Some(measure),
        None,
    )
}

fn military_node(facts: Facts<'_>, meta: NodeMeta) -> NodeVisual {
    let mut tags: Vec<String> = [
        ("arsenal", "Arsenal"),
        ("shipyard", "Shipyard"),
        ("port", "Port"),
    ]
    .into_iter()
    .filter(|&(key, _)| node_has_building(facts, meta.node, key))
    .map(|(_, label)| label.to_owned())
    .collect();
    let forces_here: Vec<_> = facts
        .snapshot
        .formations
        .ids()
        .filter(|id| {
            let row = facts.snapshot.formations[*id];
            row.node == meta.node && row.voyage.is_none()
        })
        .collect();
    if !forces_here.is_empty() {
        tags.push(format!("{} force(s)", forces_here.len()));
    }
    let arms = facts
        .defs
        .goods
        .ids()
        .find(|id| facts.defs.goods[*id].key == "arms_munitions");
    let fill = if !forces_here.is_empty() {
        Color32::from_rgb(110, 178, 140)
    } else if tags.is_empty() {
        Color32::from_rgb(56, 64, 76)
    } else {
        Color32::from_rgb(92, 152, 186)
    };
    let note = if forces_here.is_empty() {
        "No active fronts or fleets here".to_owned()
    } else {
        forces_here
            .iter()
            .map(|id| facts.formation(*id))
            .collect::<Vec<_>>()
            .join(", ")
    };
    meta.visual(
        fill,
        meta.owner_color,
        (!tags.is_empty()).then(|| tags.join(" · ")),
        Subject::Node(meta.node),
        arms.map(|good| Measure::Stock(meta.node, good)),
        Some(note),
    )
}

fn node_has_building(facts: Facts<'_>, node: NodeId, key: &str) -> bool {
    facts.snapshot.buildings.ids().any(|id| {
        let row = facts.snapshot.buildings[id];
        row.node == node && facts.defs.buildings[row.building_type].key == key
    })
}
