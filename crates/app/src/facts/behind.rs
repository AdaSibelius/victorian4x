//! Where a click on a term of a derivation leads.

use defs::{Cause, Corporate, Measure, NodeId, Posting, Rate};

use super::Facts;
use crate::selection::{Selection, Subject};

impl Facts<'_> {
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
                Cause::Militia(id) | Cause::Occupied(id) | Cause::WarGoal(id) => Subject::Node(id),
                Cause::Formation(id) => Subject::Formation(id),
                Cause::Treaty(id) => Subject::Treaty(id),
                Cause::Reparations(id) => Subject::Country(id),
                Cause::Company(id) => Subject::Company(id),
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
            (
                Measure::Price(node, good) | Measure::PriceOverNormal(node, good),
                Cause::Scarcity,
            ) => Measure::Demand(node, good),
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
            (
                Measure::Wealth(id),
                Cause::Wages | Cause::StatePay | Cause::ServiceEarnings | Cause::BuildingEarnings,
            )
            | (Measure::UnpaidWork(id), Cause::WagesDue) => Measure::Wage(id),
            (Measure::Wealth(id), Cause::Keep) if self.snapshot.pops[id].enslaved => {
                Measure::UnpaidWork(id)
            }
            (Measure::StandardOfLiving(id), Cause::BasicNeed(good) | Cause::LuxuryNeed(good)) => {
                Measure::Price(self.snapshot.pops[id].node, good)
            }
            (Measure::NodeStandardOfLiving(_), Cause::Pop(id)) => Measure::StandardOfLiving(id),
            (Measure::AverageStandardOfLiving(_), Cause::Node(id)) => {
                Measure::NodeStandardOfLiving(id)
            }
            (Measure::PopSize(id), Cause::HungerDeaths) => Measure::StandardOfLiving(id),
            (Measure::Wealth(id), _) => {
                let country = self.snapshot.owners[self.snapshot.pops[id].node]?;
                match cause {
                    Cause::TaxPaid => Measure::Rate(country, Rate::IncomeTax),
                    Cause::LandTaxPaid => Measure::Rate(country, Rate::LandTax),
                    Cause::ExcisePaid => Measure::Rate(country, Rate::Comforts),
                    Cause::ReliefReceived => Measure::Rate(country, Rate::PoorRelief),
                    Cause::BankLoans => Measure::Notes(country),
                    _ => return None,
                }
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
            (Measure::Unrest(country), Cause::Living(living)) => Measure::LivingBy(country, living),
            (Measure::Unrest(country), Cause::LeaningTo(group)) => {
                Measure::Approval(country, group)
            }
            (Measure::Approval(country, group), Cause::LivingStandard) => {
                Measure::GroupLiving(country, group)
            }
            (Measure::Approval(country, group), Cause::RealWage) => {
                Measure::GroupRealWage(country, group)
            }
            (Measure::Approval(country, _), Cause::IncomeTax) => {
                Measure::Rate(country, Rate::IncomeTax)
            }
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
            (Measure::YearNet(id), _) => Measure::YearPosted(id, posting?),
            (Measure::Treasury(id) | Measure::WeekNet(id), _) => Measure::WeekPosted(id, posting?),
            _ => {
                let budget = self.budget_measure_behind(measure, cause);
                let budget = budget.or_else(|| self.company_measure_behind(measure, cause));
                let budget = budget.or_else(|| self.crisis_measure_behind(measure, cause));
                return budget.or_else(|| self.diplomatic_measure_behind(measure, cause));
            }
        };
        Some(deeper)
    }

    fn budget_measure_behind(self, measure: Measure, cause: Cause) -> Option<Measure> {
        let owner = |node: NodeId| self.snapshot.owners[node];
        Some(match (measure, cause) {
            (Measure::Debt(country) | Measure::DebtYears(country), Cause::LentBy(lender)) => {
                Measure::Bonds { country, lender }
            }
            (Measure::WeekPosted(country, Posting::Interest), Cause::LentBy(lender)) => {
                Measure::BondCost { country, lender }
            }
            (Measure::WeekPosted(country, _), Cause::BankLoans) => Measure::Notes(country),
            (Measure::BondCost { country, lender }, Cause::Debt) => {
                Measure::Bonds { country, lender }
            }
            (Measure::BondCost { country, lender }, Cause::Interest) => {
                Measure::BondInterest { country, lender }
            }
            (Measure::InterestAsked(country), Cause::Debt) => Measure::DebtYears(country),
            (Measure::Approval(country, _), Cause::Bankruptcy) => Measure::Debt(country),
            (Measure::Money(country), Cause::Treasury) => Measure::Treasury(country),
            (Measure::Price(node, _), Cause::PriceLevel) => Measure::PricesPaid(owner(node)?),
            (Measure::Wage(pop), Cause::PriceLevel) => {
                Measure::PricesPaid(owner(self.snapshot.pops[pop].node)?)
            }
            (Measure::FreightCost(_), Cause::DuesAt(node)) => {
                Measure::Rate(owner(node)?, Rate::PortDues)
            }
            _ => return None,
        })
    }

    fn company_measure_behind(self, measure: Measure, cause: Cause) -> Option<Measure> {
        Some(match (measure, cause) {
            (Measure::LinkCapacity(id), Cause::Corporate(Corporate::Repair)) => {
                Measure::LinkCondition(id)
            }
            (Measure::HeldBack(id, good), Cause::Corporate(Corporate::MarketShare)) => {
                Measure::MarketShare(id, good)
            }
            (Measure::CharterFee(id), Cause::Corporate(Corporate::Worth)) => {
                Measure::CompanyWorth(id)
            }
            (Measure::CompanyWorth(id), Cause::Corporate(Corporate::CashAtHand)) => {
                Measure::CompanyCash(id)
            }
            (
                Measure::CompanyCash(id),
                Cause::Corporate(Corporate::PassedOn)
                | Cause::Corporate(Corporate::Fares)
                | Cause::Corporate(Corporate::Surcharges)
                | Cause::Corporate(Corporate::UpkeepGoods),
            ) => Measure::CompanyProfit(id),
            (Measure::CompanyCash(id), Cause::Corporate(Corporate::ProfitTax)) => {
                Measure::CompanyTax(id)
            }
            (Measure::WeekPosted(_, Posting::ProfitTax), Cause::Company(id)) => {
                Measure::CompanyTax(id)
            }
            (Measure::WeekPosted(..), Cause::Company(id)) => Measure::CompanyCash(id),
            _ => return None,
        })
    }

    fn diplomatic_measure_behind(self, measure: Measure, cause: Cause) -> Option<Measure> {
        Some(match (measure, cause) {
            (
                Measure::NationalPower(_)
                | Measure::FrontAttack { .. }
                | Measure::FrontDefense { .. },
                Cause::Formation(id),
            ) => Measure::Power(id),
            (Measure::Power(id), Cause::Strength) => Measure::Strength(id),
            (Measure::Power(id), Cause::Readiness) => Measure::Readiness(id),
            (
                Measure::PactAcceptance {
                    country,
                    partner: other,
                    ..
                }
                | Measure::BlocWish {
                    country,
                    partner: other,
                    ..
                }
                | Measure::Threat {
                    country,
                    target: other,
                },
                Cause::Relations,
            ) => Measure::Relations(country, other),
            (
                Measure::PactAcceptance { country, .. }
                | Measure::Threat { country, .. }
                | Measure::Submission { country, .. },
                Cause::MilitaryStrength,
            ) => Measure::NationalPower(country),
            (
                Measure::PeaceAcceptance { war, side } | Measure::OfferAcceptance { war, side },
                Cause::WarScore,
            ) => Measure::WarScore {
                war,
                side: 1 - side,
            },
            (Measure::OfferAcceptance { war, side }, Cause::Demanded(demand)) => {
                let sides = &self.snapshot.wars[war].sides;
                Measure::DemandCost {
                    country: *sides[1 - side].members.first()?,
                    target: *sides[side].members.first()?,
                    demand,
                }
            }
            (Measure::ColonyProgress(node), Cause::ColonyGrowth) => Measure::ColonyGrowth(node),
            _ => return None,
        })
    }
}
