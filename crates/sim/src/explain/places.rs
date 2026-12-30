//! Derivations of what buildings, markets, links, and building sites show.

use defs::{BuildingId, GoodId, LinkId, NodeId, ProjectId, Term};

use super::as_set;
use crate::state::{Project, UnitOrder};
use crate::{economy, forces, World};

impl World {
    /// Units of `good` a building made in its last weekly production.
    pub fn explain_output(
        &self,
        building: BuildingId,
        good: GoodId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        match &self.state.buildings.last_run[building] {
            Some(run) => {
                let skill = self.state.companies.skill_of(building);
                economy::explain_output(&self.defs, run, skill, good, out)
            }
            None => 0.0,
        }
    }

    /// Levels of a building. They stand there, so there is nothing to derive.
    pub fn explain_building_level(&self, building: BuildingId, out: Option<&mut Vec<Term>>) -> f64 {
        as_set(f64::from(self.state.buildings.level[building]), out)
    }

    /// People at work in a building in its last weekly production.
    pub fn explain_workers(&self, building: BuildingId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_workers(&self.state, &self.defs, building, out)
    }

    /// Share of the equipment a building needs that is installed: the scarcest good decides.
    pub fn explain_equipment_condition(
        &self,
        building: BuildingId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        economy::explain_condition(&self.state, &self.defs, building, out)
    }

    /// Share of the work on a project or an order for units that is done. 0 for one that is over.
    pub fn explain_progress(&self, project: ProjectId, out: Option<&mut Vec<Term>>) -> f64 {
        if let Some(order) = self.unit_order(project) {
            return forces::explain_progress(&self.state, &self.defs, order, out);
        }
        self.project(project).map_or(0.0, |project| {
            economy::explain_progress(&self.defs, project, out)
        })
    }

    /// Share of the goods a project or an order for units needs that are on site, by their cost at
    /// base prices. 0 for one that is over.
    pub fn explain_materials(&self, project: ProjectId, out: Option<&mut Vec<Term>>) -> f64 {
        if let Some(order) = self.unit_order(project) {
            return forces::explain_materials(&self.state, &self.defs, order, out);
        }
        self.project(project).map_or(0.0, |project| {
            economy::explain_materials(&self.defs, project, out)
        })
    }

    /// Pounds per unit of `good` at a node.
    pub fn explain_price(&self, node: NodeId, good: GoodId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_price(&self.defs, &self.state.nodes.market[node], good, out)
    }

    /// How far the price is above normal, as a share of that. Normal is the base price at the price
    /// level of the country.
    pub fn explain_price_over_normal(
        &self,
        node: NodeId,
        good: GoodId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        economy::explain_price_over_normal(&self.defs, &self.state.nodes.market[node], good, out)
    }

    /// Units of `good` offered at the last market.
    pub fn explain_supply(&self, node: NodeId, good: GoodId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_supply(&self.state.nodes.market[node], good, out)
    }

    /// Units of `good` ordered at the last market.
    pub fn explain_demand(&self, node: NodeId, good: GoodId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_demand(&self.state.nodes.market[node], good, out)
    }

    /// Units of `good` for sale at a node now.
    pub fn explain_stock(&self, node: NodeId, good: GoodId, out: Option<&mut Vec<Term>>) -> f64 {
        let local = self.state.buildings_at(node);
        economy::explain_stock(&self.state, node, local, good, out)
    }

    /// Units of `good` that arrived at a node in the last seven days, less those sent away.
    pub fn explain_net_flow(&self, node: NodeId, good: GoodId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_net_flow(&self.state, node, good, out)
    }

    /// Levels of a link. They are there, so there is nothing to derive.
    pub fn explain_link_level(&self, link: LinkId, out: Option<&mut Vec<Term>>) -> f64 {
        as_set(f64::from(self.state.links.level[link]), out)
    }

    /// Tons a link can take in any seven days.
    pub fn explain_link_capacity(&self, link: LinkId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_link_capacity(&self.defs, &self.state, link, out)
    }

    /// Share of a link's capacity that the cargo of the last seven days used, by good.
    pub fn explain_link_load(&self, link: LinkId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_link_load(&self.defs, &self.state, link, out)
    }

    /// Pounds to bring one ton over a link at its present load.
    pub fn explain_freight_cost(&self, link: LinkId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_link_cost(&self.defs, &self.state, link, out)
    }

    /// The part of the freight cost that a load above 90% adds.
    pub fn explain_congestion_surcharge(&self, link: LinkId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_congestion_surcharge(&self.defs, &self.state, link, out)
    }

    /// The same as [`World::transit_days`].
    pub fn explain_transit_days(&self, link: LinkId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_transit_days(&self.defs, link, out)
    }

    /// Days from one end of a link to the other.
    pub fn transit_days(&self, link: LinkId) -> u32 {
        economy::transit_days(&self.defs, link)
    }

    /// The building that offered the most of `good` at the last market.
    pub fn top_supplier(&self, node: NodeId, good: GoodId) -> Option<BuildingId> {
        economy::top_supplier(&self.state.nodes.market[node], good)
    }

    fn project(&self, project: ProjectId) -> Option<&Project> {
        let (node, at) = self.state.find_project(project)?;
        Some(&self.state.nodes.projects[node][at])
    }

    fn unit_order(&self, order: ProjectId) -> Option<&UnitOrder> {
        let (yard, at) = self.state.find_unit_order(order)?;
        Some(&self.state.forces.yards[&yard][at])
    }
}
