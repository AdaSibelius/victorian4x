//! The one thing the player is looking at, whichever screen they picked it on.

use defs::{
    BuildingId, CountryId, GoodId, IgId, LinkId, Measure, NodeId, PopId, ProjectId, TechId,
};

/// Anything that can be selected. Ship designs, formations, treaties, and fronts join when the
/// simulation has them.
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
            Measure::BuildingLevel(building)
            | Measure::Output(building, _)
            | Measure::Workers(building)
            | Measure::EquipmentCondition(building) => Self::Building(building),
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
            | Measure::Support(pop, _) => Self::Pop(pop),
            Measure::Population(country)
            | Measure::AverageStandardOfLiving(country)
            | Measure::NationalUnemployment(country)
            | Measure::Treasury(country)
            | Measure::WeekNet(country)
            | Measure::WeekPosted(country, _)
            | Measure::YearNet(country)
            | Measure::YearPosted(country, _)
            | Measure::Debt(country)
            | Measure::CreditLimit(country)
            | Measure::CreditLeft(country)
            | Measure::IncomeTax(country)
            | Measure::TariffRate {
                importer: country, ..
            } => Self::Country(country),
        }
    }
}
