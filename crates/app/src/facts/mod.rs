//! What the shell knows about the campaign, put into words and digits.

mod behind;
pub mod blanks;
mod causes;
mod companies;
pub mod credit;
mod crises;
pub mod diplomacy;
pub mod drafts;
mod events;
mod measures;
pub mod names;
pub mod numbers;

use defs::{
    Amount, Arm, BuildingId, ComponentId, CountryId, Defs, DesignId, Figure, FormationId, GoodId,
    Id, IdVec, Measure, MethodId, NodeId, PopId, ProjectId, ProjectRow, Snapshot, TechId, Work,
    WorldCommand, YardOrderRow,
};

use crate::selection::Subject;

/// What the next day will bring to a project the player gave orders about.
pub enum Order {
    Cancel,
    MoveTo(u32),
}

/// The definitions of the campaign and its latest snapshot. Read-only.
#[derive(Clone, Copy)]
pub struct Facts<'a> {
    pub defs: &'a Defs,
    pub snapshot: &'a Snapshot,
}

/// Tells one snapshot from the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    address: usize,
    days_elapsed: u64,
    figures: usize,
    player: Option<CountryId>,
}

impl<'a> Facts<'a> {
    /// What to keep results by that take long to work out. `None` on small maps, where they do not.
    pub fn stamp(self) -> Option<Stamp> {
        (self.defs.scenario.nodes.len() > 200).then(|| Stamp {
            address: std::ptr::from_ref::<Snapshot>(self.snapshot) as usize,
            days_elapsed: self.snapshot.days_elapsed,
            figures: self.snapshot.figures.len(),
            player: self.player(),
        })
    }

    /// The country the player governs.
    pub fn player(self) -> Option<CountryId> {
        self.defs.scenario.player
    }

    pub fn is_ours(self, node: NodeId) -> bool {
        self.player().is_some() && self.snapshot.owners[node] == self.player()
    }

    pub fn our_nodes(self) -> impl Iterator<Item = NodeId> + 'a {
        let nodes = self.snapshot.owners.ids();
        nodes.filter(move |node| self.is_ours(*node))
    }

    /// Abolition leaves pops without anyone in them.
    pub fn inhabited_pops(self) -> impl Iterator<Item = PopId> + 'a {
        let pops = self.snapshot.pops.ids();
        pops.filter(move |pop| {
            let left = self.snapshot.pops[*pop].enslaved
                && self.value(Measure::PopSize(*pop)) == Some(0.0);
            !left
        })
    }

    /// `None` for what is gone, such as a finished project.
    pub fn figure(self, measure: Measure) -> Option<&'a Figure> {
        self.snapshot.figures.get(&measure)
    }

    pub fn value(self, measure: Measure) -> Option<f64> {
        self.figure(measure).map(|figure| figure.value)
    }

    /// One figure of everything of a sort, such as the size of each of `count` pops. For large parts
    /// of them, to walk along the figures is much faster than to look up each one.
    pub fn values_of<I: Id>(self, count: usize, kind: fn(I) -> Measure) -> IdVec<I, Option<f64>> {
        let ids = (0..count).filter_map(I::from_index).map(kind);
        let last = count.checked_sub(1).and_then(I::from_index).map(kind);
        let ends = ids.clone().next().zip(last);
        let figures = ends.map(|(first, last)| self.snapshot.figures.range(first..=last));
        let mut figures = figures.into_iter().flatten().peekable();
        let values = ids.map(|measure| {
            let figure = figures.next_if(|(found, _)| **found == measure);
            figure.map(|(_, figure)| figure.value)
        });
        values.collect()
    }

    /// One figure of every market at a place, good by good. To walk along the figures is much
    /// faster than to look up each of them.
    pub fn markets_at(
        self,
        node: NodeId,
        kind: fn(NodeId, GoodId) -> Measure,
    ) -> impl Iterator<Item = (GoodId, f64)> + 'a {
        let figures = self.snapshot.figures.range(kind(node, GoodId(0))..);
        figures.map_while(move |(measure, figure)| match Subject::of(*measure) {
            Subject::Market(_, good) if kind(node, good) == *measure => Some((good, figure.value)),
            _ => None,
        })
    }

    pub fn project(self, id: ProjectId) -> Option<&'a ProjectRow> {
        self.snapshot.projects.iter().find(|row| row.id == id)
    }

    pub fn yard_order(self, id: ProjectId) -> Option<&'a YardOrderRow> {
        self.snapshot.yard_orders.iter().find(|row| row.id == id)
    }

    pub fn project_node(self, id: ProjectId) -> Option<NodeId> {
        self.project(id)
            .map(|row| row.node)
            .or_else(|| self.yard_order(id).map(|row| row.node))
    }

    /// Whether a saved design is a ship class or an army pattern.
    pub fn design_arm(self, id: DesignId) -> Option<Arm> {
        let row = self.snapshot.designs.get(id)?;
        let first = row.parts.iter().next()?;
        Some(self.defs.components[first.component].kind.arm())
    }

    /// Whether `node` has a commercial port building.
    pub fn has_port(self, node: NodeId) -> bool {
        self.snapshot.buildings.ids().any(|id| {
            let row = self.snapshot.buildings[id];
            row.node == node && self.defs.buildings[row.building_type].key == "port"
        })
    }

    /// Whether `building` can build units of `arm` (ships also need a port at the node).
    pub fn is_yard(self, building: BuildingId, arm: Arm) -> bool {
        let Some(row) = self.snapshot.buildings.get(building) else {
            return false;
        };
        let ok = self
            .defs
            .military
            .yards
            .iter()
            .any(|y| y.building == row.building_type && y.builds == arm);
        ok && (arm != Arm::Ships || self.has_port(row.node))
    }

    /// The goods that a project uses up.
    pub fn construction_cost(self, work: Work) -> &'a [Amount] {
        match work {
            Work::Building { building_type, .. } => {
                &self.defs.buildings[building_type].construction_cost
            }
            Work::Link(link) => {
                &self.defs.link_modes[self.defs.scenario.links[link].mode].upgrade_cost
            }
        }
    }

    /// The tech that keeps the player from using a method.
    pub fn missing_tech(self, method: MethodId) -> Option<TechId> {
        let needed = self.defs.methods[method].unlocked_by?;
        let known = &self.snapshot.techs[self.player()?];
        (!known.contains(&needed)).then_some(needed)
    }

    /// Whether the player has unlocked `component`.
    pub fn is_component_unlocked(self, component: ComponentId) -> bool {
        let Some(player) = self.player() else {
            return false;
        };
        self.snapshot.unlocked_components[player].contains(&component)
    }

    /// The tech that keeps the player from using `component`.
    pub fn missing_component_tech(self, component: ComponentId) -> Option<TechId> {
        let needed = self.defs.components[component].unlocked_by?;
        (!self.is_component_unlocked(component)).then_some(needed)
    }

    /// What the player ordered most recently and the next day will bring.
    pub fn ordered<T>(self, find: impl Fn(&WorldCommand) -> Option<T>) -> Option<T> {
        self.snapshot.waiting.iter().rev().find_map(find)
    }

    /// The first `MoveFormation` queued today for `id`. A second `MoveFormation` for the same
    /// formation on the same day is ignored by `sim`, so never treat it as the effective order.
    pub fn pending_move(self, id: FormationId) -> Option<NodeId> {
        self.snapshot
            .waiting
            .iter()
            .find_map(|command| match command {
                WorldCommand::MoveFormation {
                    formation, node, ..
                } if *formation == id => Some(*node),
                _ => None,
            })
    }

    pub fn pending_saves(self) -> usize {
        let Some(player) = self.player() else {
            return 0;
        };
        self.snapshot
            .waiting
            .iter()
            .filter(
                |cmd| matches!(cmd, WorldCommand::SaveDesign { country, .. } if *country == player),
            )
            .count()
    }

    pub fn project_order(self, id: ProjectId) -> Option<Order> {
        self.ordered(|command| match command {
            WorldCommand::CancelProject { project, .. } if *project == id => Some(Order::Cancel),
            WorldCommand::MoveProject { project, place, .. } if *project == id => {
                Some(Order::MoveTo(*place))
            }
            _ => None,
        })
    }
}
