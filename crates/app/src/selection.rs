//! The one thing the player is looking at, whichever screen they picked it on.

use defs::{
    BuildingId, CompanyId, CountryId, DesignId, DesignStat, FormationId, FrontId, GoodId, IgId,
    LinkId, Measure, NodeId, Parts, PopId, ProjectId, TechId, TreatyId, TreatyTerms, WarId, Work,
};

use crate::facts::diplomacy::DraftDemands;
use crate::facts::Facts;

/// Anything that can be selected.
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
    Company(CompanyId),
    Pop(PopId),
    InterestGroup(IgId),
    Tech(TechId),
    Design(DesignId),
    Formation(FormationId),
    Treaty(TreatyId),
    /// A diplomatic play, or the war that came of it.
    War(WarId),
    Front(FrontId),
    /// What the other side would answer to demands that are not made yet.
    DraftDemands(DraftDemands),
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
            | Measure::PriceOverNormal(node, good)
            | Measure::Supply(node, good)
            | Measure::Demand(node, good)
            | Measure::Stock(node, good)
            | Measure::NetFlow(node, good) => Self::Market(node, good),
            Measure::NodeStandardOfLiving(node)
            | Measure::ColonyProgress(node)
            | Measure::ColonyGrowth(node) => Self::Node(node),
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
            | Measure::TransitDays(link)
            | Measure::LinkEarnings(link)
            | Measure::LinkCondition(link)
            | Measure::Blockade(link) => Self::Link(link),
            Measure::Sites(company)
            | Measure::CompanyCash(company)
            | Measure::CompanyProfit(company)
            | Measure::CompanyTax(company)
            | Measure::CompanyWorth(company)
            | Measure::MarketShare(company, _)
            | Measure::HeldBack(company, _)
            | Measure::CharterFee(company)
            | Measure::CharterDays(company) => Self::Company(company),
            Measure::PopSize(pop)
            | Measure::Wealth(pop)
            | Measure::StandardOfLiving(pop)
            | Measure::Wage(pop)
            | Measure::Unemployment(pop)
            | Measure::Support(pop, _)
            | Measure::RealWage(pop)
            | Measure::UnpaidWork(pop) => Self::Pop(pop),
            Measure::Clout(_, group)
            | Measure::Approval(_, group)
            | Measure::GroupRealWage(_, group)
            | Measure::GroupLiving(_, group) => Self::InterestGroup(group),
            Measure::TechProgress(_, tech) => Self::Tech(tech),
            Measure::DesignStat(design, _) => Self::Design(design),
            Measure::Readiness(formation)
            | Measure::Upkeep(formation, _)
            | Measure::Stores(formation, _)
            | Measure::Range(formation)
            | Measure::Power(formation)
            | Measure::Strength(formation) => Self::Formation(formation),
            Measure::TreatyDays(treaty) => Self::Treaty(treaty),
            Measure::Crisis(measure) => Self::War(measure.war()),
            Measure::PlayDays(war)
            | Measure::WarScore { war, .. }
            | Measure::PeaceAcceptance { war, .. }
            | Measure::OfferAcceptance { war, .. } => Self::War(war),
            Measure::FrontPosition(front)
            | Measure::FrontAdvance(front)
            | Measure::FrontAttack { front, .. }
            | Measure::FrontDefense { front, .. } => Self::Front(front),
            // What a country makes of another belongs to the one that makes up its mind.
            Measure::Relations(country, _)
            | Measure::NationalPower(country)
            | Measure::Standing(country)
            | Measure::PactAcceptance {
                partner: country, ..
            }
            | Measure::Threat { country, .. }
            | Measure::BlocWish { country, .. }
            | Measure::Submission {
                target: country, ..
            }
            | Measure::DemandCost {
                target: country, ..
            }
            | Measure::Population(country)
            | Measure::AverageStandardOfLiving(country)
            | Measure::NationalUnemployment(country)
            | Measure::LivingBy(country, _)
            | Measure::PriceIndex(country)
            | Measure::NationalFreightLoad(country)
            | Measure::NationalReadiness(country)
            | Measure::Treasury(country)
            | Measure::WeekNet(country)
            | Measure::WeekPosted(country, _)
            | Measure::YearNet(country)
            | Measure::YearPosted(country, _)
            | Measure::Debt(country)
            | Measure::DebtYears(country)
            | Measure::Reserve(country)
            | Measure::InterestAsked(country)
            | Measure::Bonds { country, .. }
            | Measure::BondInterest { country, .. }
            | Measure::BondCost { country, .. }
            | Measure::Money(country)
            | Measure::Notes(country)
            | Measure::NotesShare(country)
            | Measure::PricesPaid(country)
            | Measure::PricesWanted(country)
            | Measure::Rate(country, _)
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
            Self::Company(id) => {
                let mut buildings = facts.snapshot.buildings.iter();
                buildings.any(|row| row.node == node && row.company == Some(id))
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
            Self::Treaty(id) => facts.snapshot.treaties[id].terms == TreatyTerms::TreatyPort(node),
            Self::War(id) => {
                let fronts = facts.snapshot.fronts.iter();
                let mut fronts = fronts.filter(|front| front.war == id && front.open);
                fronts.any(|front| front.ends.contains(&node))
            }
            Self::Front(id) => facts.snapshot.fronts[id].ends.contains(&node),
            Self::DraftDemands(draft) => {
                let mut demands = draft.demands.iter();
                demands.any(|demand| demand.node() == Some(node))
            }
            Self::Design(_) | Self::DraftStat(..) => false,
        }
    }

    /// Whether `self` should highlight `link` on the schematic map.
    pub fn highlights_link(self, facts: Facts<'_>, link: LinkId) -> bool {
        match self {
            Self::Link(id) => id == link,
            Self::Company(id) => facts.snapshot.links[link].carriers.contains(&Some(id)),
            Self::Front(id) => facts.snapshot.fronts[id].link == link,
            Self::War(id) => {
                let mut fronts = facts.snapshot.fronts.iter();
                fronts.any(|front| front.war == id && front.open && front.link == link)
            }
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
            Self::Company(company) => match row {
                Self::Building(id) => facts.snapshot.buildings[id].company == Some(company),
                Self::Link(id) => facts.snapshot.links[id].carriers.contains(&Some(company)),
                _ => false,
            },
            Self::Country(country) => match row {
                Self::Company(id) => facts.snapshot.companies[id].country == Some(country),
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
