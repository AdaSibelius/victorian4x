//! What a term of a derivation is called, and where a click on it leads.

use defs::{Cause, Demand, Measure, Posting};

use super::names::posting_name;
use super::Facts;
use crate::selection::{Selection, Subject};

impl Facts<'_> {
    pub fn cause(self, cause: Cause) -> String {
        let name = match cause {
            Cause::Building(id) => return self.building(id),
            Cause::Pop(id) => return self.pop(id),
            Cause::Node(id) => self.node(id),
            Cause::Link(id) => return self.link(id),
            Cause::Good(id) => self.good(id),
            Cause::Staff(id) => &self.defs.professions[id].name,
            Cause::LeaningTo(id) => &self.defs.interest_groups[id].name,
            Cause::Whole => "All",
            Cause::AsSet => "As it stands",
            Cause::Unrecorded => "Not recorded by an older version",
            Cause::BaseOutput => "Base output of its levels",
            Cause::Harvest => "Harvest",
            Cause::Throughput => "Size of the building",
            Cause::Staffing => "Jobs filled",
            Cause::InputFill => "Inputs in store",
            Cause::EquipmentCondition => "Equipment condition",
            Cause::BasePrice => "Base price",
            Cause::ReferenceWage => "Reference wage",
            Cause::CarriedOver => "Carried over from before",
            Cause::Scarcity => "Demand against supply",
            Cause::OrdersForNeeds => "Basic needs",
            Cause::OrdersForForces => "Army and navy",
            Cause::OrdersForInputs => "Inputs of buildings",
            Cause::OrdersForConstruction => "Construction and equipment",
            Cause::OrdersForLuxuries => "Luxuries",
            Cause::DaysLeft => "Days of work left",
            Cause::BasicNeed(good) => return format!("{} as a basic need", self.good(good)),
            Cause::LuxuryNeed(good) => return format!("{} as a luxury", self.good(good)),
            Cause::PeopleBefore => "Before the last monthly count",
            Cause::Births => "Births",
            Cause::Deaths => "Deaths",
            Cause::HungerDeaths => "Deaths from hunger",
            Cause::Migration => "Moved in, less moved away",
            Cause::Wages => "Wages",
            Cause::Dividends => "Dividends",
            Cause::FreightEarnings => "Freight earnings",
            Cause::TaxPaid => "Income tax",
            Cause::BasicPurchases => "Basic needs bought",
            Cause::LuxuryPurchases => "Luxuries bought",
            Cause::OpeningBalance => "Before this week's settlement",
            Cause::IncomeTax => posting_name(Posting::IncomeTax),
            Cause::PublicWages => posting_name(Posting::PublicWages),
            Cause::PublicPurchases => posting_name(Posting::PublicPurchases),
            Cause::ConstructionMaterials => posting_name(Posting::ConstructionMaterials),
            Cause::StartupCapital => posting_name(Posting::StartupCapital),
            Cause::Tariffs => posting_name(Posting::Tariffs),
            Cause::TariffOn { partner, good } => {
                return format!("{} from {}", self.good(good), self.country(partner));
            }
            Cause::CreditLimit => "Credit limit",
            Cause::Debt => "Debt",
            Cause::QuarterTo(date) => return format!("13 weeks to {date}"),
            Cause::Distance => "Distance",
            Cause::WholeDays => "Rounded up to whole days",
            Cause::Congestion => "Congestion above 90% load",
            Cause::LinkLevels => "Levels of the link",
            Cause::Blockade => "Blockade",
            Cause::Cargo(good) => self.good(good),
            Cause::ArrivedFrom(node) => return format!("Arrived from {}", self.node(node)),
            Cause::SentTo(node) => return format!("Sent to {}", self.node(node)),
            Cause::Law(id) => &self.defs.governance.laws[id].name,
            Cause::LivingStandard => "Standard of living",
            Cause::RealWage => "What wages buy",
            Cause::TariffsOn(good) => return format!("Tariffs on {}", self.good(good)),
            Cause::Tech(id) => &self.defs.techs[id].name,
            Cause::ResearchShare => "Share of the research points",
            Cause::ResearchLeft => "Research left",
            Cause::Governing(node) => return format!("Governing {}", self.node(node)),
            Cause::ColonyAt(node) => return format!("Colony at {}", self.node(node)),
            Cause::ColonyGrowth => "Growth when nothing is missing",
            Cause::Bureaucracy => "Bureaucracy to spare",
            Cause::ColonySupplies => "Supplies on site",
            Cause::EarlierMonths => "Earlier months",
            Cause::Component(id) => &self.defs.components[id].name,
            Cause::Formation(id) => return self.formation(id),
            Cause::Units => "Number of ships or armies",
            Cause::EnginePower => "Power of its engines",
            Cause::Displacement => "Displacement",
            Cause::Soldiers => "Soldiers",
            Cause::Provisions => "Provisions on board",
            Cause::CoalAboard => "Coal on board",
            Cause::AtAnchor => "Low fires in port",
            Cause::OnPatrol => "Lower fires on patrol",
            Cause::Strength => "Strength left after losses",
            Cause::Firepower => "Firepower",
            Cause::Armor => "Armor",
            Cause::Readiness => "Readiness",
            Cause::SuppliesAtHand => "Supplies at hand",
            Cause::Treaty(id) => return format!("Treaty {}", id.0 + 1),
            Cause::TariffsBetween => "Tariffs between them",
            Cause::PastDeeds => "Past deeds",
            Cause::AtWar => "At war",
            Cause::Relations => "Relations",
            Cause::PactItself => "The pact itself",
            Cause::MilitaryStrength => "Fleets and armies",
            Cause::Reparations(country) => {
                return format!("Reparations with {}", self.country(country));
            }
            Cause::Militia(node) => return format!("People of {}", self.node(node)),
            Cause::Landing => "Landing from ships",
            Cause::SeaControl => "Control of the sea lane",
            Cause::LaneLength => "Length of the sea lane",
            Cause::Attack => "Attack",
            Cause::Defense => "Defense",
            Cause::Limit => "Limit",
            Cause::Occupied(node) => return format!("{} occupied", self.node(node)),
            Cause::WarGoal(node) => return format!("{} as a war goal", self.node(node)),
            Cause::Battles => "Battles",
            Cause::TradeStopped => "Sea trade stopped",
            Cause::WarScore => "War score",
            Cause::WarWeariness => "War weariness",
            Cause::Demanded(Demand::Cession(node)) => {
                return format!("Ceding {}", self.node(node));
            }
            Cause::Demanded(Demand::TreatyPort(node)) => {
                return format!("A treaty port at {}", self.node(node));
            }
            Cause::Demanded(Demand::Reparations) => "Reparations",
        };
        name.to_owned()
    }

    /// What stands behind a term of `measure`.
    pub fn behind(self, measure: Measure, cause: Cause) -> Option<Selection> {
        let deeper = self.measure_behind(measure, cause);
        deeper.map(Selection::from).or_else(|| {
            let subject = match cause {
                Cause::Building(id) => Subject::Building(id),
                Cause::Pop(id) => Subject::Pop(id),
                Cause::Node(id) | Cause::ArrivedFrom(id) | Cause::SentTo(id) => Subject::Node(id),
                Cause::Link(id) => Subject::Link(id),
                Cause::Good(id) | Cause::Cargo(id) => Subject::Good(id),
                Cause::LeaningTo(id) => Subject::InterestGroup(id),
                Cause::Tech(id) => Subject::Tech(id),
                Cause::Governing(id) | Cause::ColonyAt(id) => Subject::Node(id),
                Cause::Formation(id) => Subject::Formation(id),
                _ => return None,
            };
            Some(subject.into())
        })
    }

    fn measure_behind(self, measure: Measure, cause: Cause) -> Option<Measure> {
        let posting = Posting::ALL
            .into_iter()
            .find(|posting| posting.cause() == cause);
        let deeper = match (measure, cause) {
            (Measure::Price(node, good) | Measure::PriceOverBase(node, good), Cause::Scarcity) => {
                Measure::Demand(node, good)
            }
            (Measure::Supply(_, good) | Measure::Stock(_, good), Cause::Building(id)) => {
                Measure::Output(id, good)
            }
            (
                Measure::Output(id, _) | Measure::YardWork(id),
                Cause::BaseOutput | Cause::Throughput,
            ) => Measure::BuildingLevel(id),
            (Measure::Output(id, _) | Measure::YardWork(id), Cause::Staffing) => {
                Measure::Workers(id)
            }
            (Measure::Output(id, _) | Measure::YardWork(id), Cause::EquipmentCondition) => {
                Measure::EquipmentCondition(id)
            }
            (Measure::Materials(id), Cause::Good(good)) => {
                Measure::Stock(self.project_node(id)?, good)
            }
            (Measure::LinkCapacity(id), Cause::LinkLevels) => Measure::LinkLevel(id),
            (Measure::FreightCost(id) | Measure::CongestionSurcharge(id), Cause::Congestion) => {
                Measure::LinkLoad(id)
            }
            (Measure::NationalFreightLoad(_), Cause::Link(id)) => Measure::LinkLoad(id),
            (Measure::NationalReadiness(_), Cause::Formation(id)) => Measure::Readiness(id),
            (Measure::Readiness(id), Cause::Good(good)) => Measure::Stores(id, good),
            (Measure::Stores(id, _), Cause::Good(good)) => {
                Measure::Stock(self.snapshot.formations.get(id)?.node, good)
            }
            (Measure::Unemployment(_), Cause::Building(id)) => Measure::Workers(id),
            (Measure::StandardOfLiving(id), Cause::BasicNeed(good) | Cause::LuxuryNeed(good)) => {
                Measure::Price(self.snapshot.pops[id].node, good)
            }
            (Measure::NodeStandardOfLiving(_), Cause::Pop(id)) => Measure::StandardOfLiving(id),
            (Measure::AverageStandardOfLiving(_), Cause::Node(id)) => {
                Measure::NodeStandardOfLiving(id)
            }
            (Measure::PopSize(id), Cause::HungerDeaths) => Measure::StandardOfLiving(id),
            (Measure::Wealth(id), Cause::Wages) => Measure::Wage(id),
            (Measure::Wealth(id), Cause::TaxPaid) => {
                Measure::IncomeTax(self.snapshot.owners[self.snapshot.pops[id].node]?)
            }
            (Measure::WeekPosted(..), Cause::Pop(id)) => Measure::Wealth(id),
            (Measure::WeekPosted(_, Posting::PublicWages), Cause::Building(id)) => {
                Measure::Workers(id)
            }
            (Measure::WeekPosted(_, Posting::PublicPurchases), Cause::Formation(id)) => {
                Measure::Readiness(id)
            }
            (Measure::WeekPosted(importer, _), Cause::TariffOn { partner, good }) => {
                Measure::TariffRate {
                    importer,
                    partner,
                    good,
                }
            }
            (Measure::AverageTariff(importer, good), Cause::TariffOn { partner, .. }) => {
                Measure::TariffRate {
                    importer,
                    partner,
                    good,
                }
            }
            (Measure::Unrest(country), Cause::LeaningTo(group)) => {
                Measure::Approval(country, group)
            }
            (Measure::Approval(country, group), Cause::LivingStandard) => {
                Measure::GroupLiving(country, group)
            }
            (Measure::Approval(country, group), Cause::RealWage) => {
                Measure::GroupRealWage(country, group)
            }
            (Measure::Approval(country, _), Cause::IncomeTax) => Measure::IncomeTax(country),
            (Measure::Approval(country, _), Cause::TariffsOn(good)) => {
                Measure::AverageTariff(country, good)
            }
            (Measure::GroupLiving(..), Cause::Pop(pop)) => Measure::StandardOfLiving(pop),
            (Measure::GroupRealWage(..), Cause::Pop(pop)) => Measure::RealWage(pop),
            (Measure::Clout(..), Cause::Pop(pop)) => Measure::PopSize(pop),
            (Measure::Bureaucracy(_), Cause::Pop(pop)) => Measure::PopSize(pop),
            (Measure::ResearchPoints(_) | Measure::BranchPoints(..), Cause::Building(id)) => {
                Measure::Workers(id)
            }
            (Measure::ResearchPoints(_) | Measure::BranchPoints(..), Cause::Pop(pop)) => {
                Measure::PopSize(pop)
            }
            (Measure::CreditLeft(id), Cause::CreditLimit) => Measure::CreditLimit(id),
            (Measure::CreditLeft(id), Cause::Debt) => Measure::Debt(id),
            (Measure::YearNet(id), _) => Measure::YearPosted(id, posting?),
            (Measure::Treasury(id) | Measure::WeekNet(id) | Measure::Debt(id), _) => {
                Measure::WeekPosted(id, posting?)
            }
            _ => return None,
        };
        Some(deeper)
    }
}
