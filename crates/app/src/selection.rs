//! The one thing the player is looking at, whichever screen they picked it on.

use defs::{
    BuildingId, CountryId, DesignId, DesignStat, FormationId, GoodId, IgId, LinkId, Measure,
    NodeId, Parts, PopId, ProjectId, TechId, Work,
};

use crate::facts::Facts;

/// Maximum selection snapshots kept in navigation history (`⌘[` / `⌘]`).
const MAX_HISTORY: usize = 64;

/// Anything that can be selected. Treaties and fronts join when the simulation has them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
    Country(CountryId),
    Node(NodeId),
    /// The trade in one good at one node.
    Market(NodeId, GoodId),
    Good(GoodId),
    Building(BuildingId),
    Project(ProjectId),
    Link(LinkId),
    Pop(PopId),
    InterestGroup(IgId),
    Tech(TechId),
    Design(DesignId),
    Formation(FormationId),
    /// One derived stat of an unsaved draft in the F9 designer.
    DraftStat(Parts, DesignStat),
}

/// A subject, or one number of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selection {
    pub subject: Subject,
    /// The number whose derivation is shown.
    pub measure: Option<Measure>,
}

impl From<Subject> for Selection {
    fn from(subject: Subject) -> Self {
        Self {
            subject,
            measure: None,
        }
    }
}

impl From<Measure> for Selection {
    fn from(measure: Measure) -> Self {
        Self {
            subject: Subject::of(measure),
            measure: Some(measure),
        }
    }
}

impl Subject {
    pub fn of(measure: Measure) -> Self {
        match measure {
            Measure::Price(node, good)
            | Measure::PriceOverBase(node, good)
            | Measure::Supply(node, good)
            | Measure::Demand(node, good)
            | Measure::Stock(node, good)
            | Measure::NetFlow(node, good) => Self::Market(node, good),
            Measure::NodeStandardOfLiving(node) => Self::Node(node),
            Measure::BuildingLevel(building)
            | Measure::Output(building, _)
            | Measure::Workers(building)
            | Measure::EquipmentCondition(building)
            | Measure::YardWork(building) => Self::Building(building),
            Measure::Progress(project) | Measure::Materials(project) => Self::Project(project),
            Measure::LinkLevel(link)
            | Measure::LinkCapacity(link)
            | Measure::LinkLoad(link)
            | Measure::FreightCost(link)
            | Measure::CongestionSurcharge(link)
            | Measure::TransitDays(link) => Self::Link(link),
            Measure::PopSize(pop)
            | Measure::Wealth(pop)
            | Measure::StandardOfLiving(pop)
            | Measure::Wage(pop)
            | Measure::Unemployment(pop)
            | Measure::Support(pop, _)
            | Measure::RealWage(pop) => Self::Pop(pop),
            Measure::Clout(_, group)
            | Measure::Approval(_, group)
            | Measure::GroupRealWage(_, group)
            | Measure::GroupLiving(_, group) => Self::InterestGroup(group),
            Measure::TechProgress(_, tech) => Self::Tech(tech),
            Measure::DesignStat(design, _) => Self::Design(design),
            Measure::Readiness(formation)
            | Measure::Upkeep(formation, _)
            | Measure::Stores(formation, _)
            | Measure::Range(formation) => Self::Formation(formation),
            Measure::Population(country)
            | Measure::AverageStandardOfLiving(country)
            | Measure::NationalUnemployment(country)
            | Measure::PriceIndex(country)
            | Measure::NationalFreightLoad(country)
            | Measure::NationalReadiness(country)
            | Measure::Treasury(country)
            | Measure::WeekNet(country)
            | Measure::WeekPosted(country, _)
            | Measure::YearNet(country)
            | Measure::YearPosted(country, _)
            | Measure::Debt(country)
            | Measure::CreditLimit(country)
            | Measure::CreditLeft(country)
            | Measure::IncomeTax(country)
            | Measure::AverageTariff(country, _)
            | Measure::Unrest(country)
            | Measure::ResearchPoints(country)
            | Measure::BranchPoints(country, _)
            | Measure::Bureaucracy(country)
            | Measure::TariffRate {
                importer: country, ..
            } => Self::Country(country),
        }
    }

    /// Whether `self` should highlight `node` on the schematic map.
    pub fn highlights_node(self, facts: Facts<'_>, node: NodeId) -> bool {
        match self {
            Self::Node(id) | Self::Market(id, _) => id == node,
            Self::Building(id) => facts.snapshot.buildings[id].node == node,
            Self::Project(id) => facts.project_node(id) == Some(node),
            Self::Pop(id) => facts.snapshot.pops[id].node == node,
            Self::Link(id) => {
                let def = &facts.defs.scenario.links[id];
                def.from == node || def.to == node
            }
            Self::Country(id) => facts.snapshot.owners[node] == Some(id),
            Self::Good(good) => facts.snapshot.buildings.ids().any(|id| {
                let row = facts.snapshot.buildings[id];
                row.node == node
                    && facts.defs.methods[row.method]
                        .outputs
                        .iter()
                        .any(|out| out.good == good)
            }),
            Self::InterestGroup(group) => facts.snapshot.pops.ids().any(|id| {
                facts.snapshot.pops[id].node == node
                    && facts
                        .value(Measure::Support(id, group))
                        .is_some_and(|share| share > 0.0)
            }),
            Self::Tech(tech) => facts.snapshot.owners[node]
                .is_some_and(|country| facts.snapshot.techs[country].contains(&tech)),
            Self::Formation(id) => facts
                .snapshot
                .formations
                .get(id)
                .is_some_and(|row| row.node == node || row.voyage.is_some_and(|v| v.to == node)),
            Self::Design(_) | Self::DraftStat(..) => false,
        }
    }

    /// Whether `self` should highlight `link` on the schematic map.
    pub fn highlights_link(self, facts: Facts<'_>, link: LinkId) -> bool {
        match self {
            Self::Link(id) => id == link,
            Self::Project(id) => facts
                .project(id)
                .is_some_and(|row| matches!(row.work, Work::Link(work_link) if work_link == link)),
            Self::Node(node) => {
                let def = &facts.defs.scenario.links[link];
                def.from == node || def.to == node
            }
            _ => false,
        }
    }

    /// Whether selecting `self` (for example on the map) should highlight a table row for `row`.
    pub fn matches_row(self, facts: Facts<'_>, row: Subject) -> bool {
        if self == row {
            return true;
        }
        match self {
            Self::Node(node) => match row {
                Self::Market(n, _) => n == node,
                Self::Building(id) => facts.snapshot.buildings[id].node == node,
                Self::Project(id) => facts.project_node(id) == Some(node),
                Self::Pop(id) => facts.snapshot.pops[id].node == node,
                Self::Formation(id) => facts
                    .snapshot
                    .formations
                    .get(id)
                    .is_some_and(|f| f.node == node),
                Self::Link(id) => {
                    let def = &facts.defs.scenario.links[id];
                    def.from == node || def.to == node
                }
                _ => false,
            },
            Self::Good(good) => matches!(row, Self::Market(_, rg) if rg == good),
            Self::Country(country) => match row {
                Self::Node(node) => facts.snapshot.owners[node] == Some(country),
                _ => false,
            },
            Self::Design(design) => match row {
                Self::Formation(id) => facts
                    .snapshot
                    .formations
                    .get(id)
                    .is_some_and(|f| f.design == design),
                _ => false,
            },
            _ => false,
        }
    }
}

/// Linear selection navigation history supporting `⌘[` (back) and `⌘]` (forward).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NavHistory {
    entries: Vec<Selection>,
    cursor: Option<usize>,
}

impl NavHistory {
    pub fn push(&mut self, selection: Selection) {
        if let Some(pos) = self.cursor {
            if self.entries.get(pos) == Some(&selection) {
                return;
            }
            self.entries.truncate(pos + 1);
        }
        self.entries.push(selection);
        if self.entries.len() > MAX_HISTORY {
            let overflow = self.entries.len() - MAX_HISTORY;
            self.entries.drain(0..overflow);
        }
        self.cursor = Some(self.entries.len() - 1);
    }

    pub fn can_back(&self) -> bool {
        self.cursor.is_some_and(|pos| pos > 0)
    }

    pub fn can_forward(&self) -> bool {
        self.cursor.is_some_and(|pos| pos + 1 < self.entries.len())
    }

    pub fn back(&mut self) -> Option<Selection> {
        let pos = self.cursor?.checked_sub(1)?;
        self.cursor = Some(pos);
        self.entries.get(pos).copied()
    }

    pub fn forward(&mut self) -> Option<Selection> {
        let pos = self.cursor? + 1;
        let entry = *self.entries.get(pos)?;
        self.cursor = Some(pos);
        Some(entry)
    }
}
