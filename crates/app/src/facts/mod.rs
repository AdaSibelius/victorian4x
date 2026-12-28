//! What the shell knows about the campaign, put into words and digits.

mod causes;
pub mod names;
pub mod numbers;

use defs::{
    Amount, CountryId, Defs, Figure, Measure, MethodId, NodeId, ProjectId, ProjectRow, Snapshot,
    TechId, Work, WorldCommand,
};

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

impl<'a> Facts<'a> {
    /// The country the player governs: the first one listed in the scenario.
    pub fn player(self) -> Option<CountryId> {
        self.defs.scenario.countries.ids().next()
    }

    pub fn is_ours(self, node: NodeId) -> bool {
        self.player().is_some() && self.snapshot.owners[node] == self.player()
    }

    pub fn our_nodes(self) -> impl Iterator<Item = NodeId> + 'a {
        let nodes = self.snapshot.owners.ids();
        nodes.filter(move |node| self.is_ours(*node))
    }

    /// `None` for what is gone, such as a finished project.
    pub fn figure(self, measure: Measure) -> Option<&'a Figure> {
        self.snapshot.figures.get(&measure)
    }

    pub fn value(self, measure: Measure) -> Option<f64> {
        self.figure(measure).map(|figure| figure.value)
    }

    pub fn project(self, id: ProjectId) -> Option<&'a ProjectRow> {
        self.snapshot.projects.iter().find(|row| row.id == id)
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

    /// What the player ordered most recently and the next day will bring.
    pub fn ordered<T>(self, find: impl Fn(&WorldCommand) -> Option<T>) -> Option<T> {
        self.snapshot.waiting.iter().rev().find_map(find)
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
