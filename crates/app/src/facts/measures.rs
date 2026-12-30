//! Names of numbers.

use defs::Measure;

use super::diplomacy::pact_name;
use super::names::{branch_name, living_name, posting_name, rate_name};
use super::Facts;

impl Facts<'_> {
    /// Without the subject it belongs to.
    pub fn measure(self, measure: Measure) -> String {
        let name = match measure {
            Measure::Price(..) => "Price",
            Measure::PriceOverNormal(..) => "Price against normal",
            Measure::Supply(..) => "Supply last week",
            Measure::Demand(..) => "Demand last week",
            Measure::Stock(..) => "Stock for sale",
            Measure::NetFlow(..) => "Net flow, 7 days",
            Measure::BuildingLevel(_) | Measure::LinkLevel(_) => "Level",
            Measure::Output(_, good) => {
                return format!("Output of {} last week", self.good(good));
            }
            Measure::Workers(_) => "Workers last week",
            Measure::EquipmentCondition(_) => "Equipment condition",
            Measure::Progress(_) => "Work done",
            Measure::Materials(_) => "Goods on site",
            Measure::LinkCapacity(_) => "Capacity, tons a week",
            Measure::LinkLoad(_) => "Load",
            Measure::FreightCost(_) => "Freight cost per ton",
            Measure::CongestionSurcharge(_) => "Congestion surcharge per ton",
            Measure::TransitDays(_) => "Transit days",
            Measure::LinkEarnings(_) => "Earned by carriers last week",
            Measure::LinkCondition(_) => "State of repair",
            Measure::Sites(_) => "Places of business",
            Measure::CompanyCash(_) => "Cash",
            Measure::CompanyProfit(_) => "Profit last week, before tax",
            Measure::CompanyTax(_) => "Profit tax last week",
            Measure::CompanyWorth(_) => "Worth",
            Measure::MarketShare(_, good) => {
                return format!("Share of the market for {}", self.good(good));
            }
            Measure::HeldBack(_, good) => {
                return format!("Output of {} held back", self.good(good));
            }
            Measure::CharterFee(_) => "Fee for a charter",
            Measure::CharterDays(_) => "Days left of its charter",
            Measure::PopSize(_) => "People",
            Measure::Wealth(_) => "Savings",
            Measure::StandardOfLiving(_) | Measure::NodeStandardOfLiving(_) => {
                "Standard of living, 0 to 20"
            }
            Measure::Wage(_) => "Wage per worker and week",
            Measure::Unemployment(_) | Measure::NationalUnemployment(_) => {
                "Workers without a living"
            }
            Measure::LivingBy(_, living) => {
                return format!("Workers living on {}", living_name(living));
            }
            Measure::Support(_, group) => {
                return format!("Leaning to {}", self.defs.interest_groups[group].name);
            }
            Measure::Population(_) => "Population",
            Measure::AverageStandardOfLiving(_) => "Average standard of living, 0 to 20",
            Measure::PriceIndex(_) => "Price index against base",
            Measure::NationalFreightLoad(_) => "Freight load",
            Measure::Treasury(_) => "Treasury",
            Measure::WeekNet(_) => "Net, this week",
            Measure::WeekPosted(_, posting) => {
                return format!("{}, this week", posting_name(posting));
            }
            Measure::YearNet(_) => "Net, 52 weeks",
            Measure::YearPosted(_, posting) => {
                return format!("{}, 52 weeks", posting_name(posting));
            }
            Measure::Debt(_) => "Debt",
            Measure::DebtYears(_) => "Debt in years of revenue",
            Measure::Reserve(_) => "Reserve that the state wants to have",
            Measure::InterestAsked(_) => "Interest that lenders ask for today",
            Measure::Bonds { lender, .. } => {
                return format!("Bonds held in {}", self.country(lender));
            }
            Measure::BondInterest { lender, .. } => {
                return format!("Interest on bonds held in {}", self.country(lender));
            }
            Measure::BondCost { lender, .. } => {
                return format!("Interest a year to {}", self.country(lender));
            }
            Measure::Money(_) => "All money in the country",
            Measure::Notes(_) => "Notes lent by the bank",
            Measure::NotesShare(_) => "Notes as a share of all money",
            Measure::PricesPaid(_) => "Prices paid, as a share of base",
            Measure::PricesWanted(_) => "Prices the bank wants, as a share of base",
            Measure::Rate(_, rate) => rate_name(rate),
            Measure::TariffRate { partner, good, .. } => {
                let (good, partner) = (self.good(good), self.country(partner));
                return format!("Tariff on {good} from {partner}");
            }
            Measure::AverageTariff(_, good) => {
                return format!("Average tariff on {}", self.good(good));
            }
            Measure::UnpaidWork(_) => "Unpaid work last week",
            Measure::RealWage(_) | Measure::GroupRealWage(..) => "Real wage",
            Measure::Clout(..) => "Clout",
            Measure::Approval(..) => "Approval",
            Measure::GroupLiving(..) => "Standard of living, 0 to 20",
            Measure::Unrest(_) => "Unrest",
            Measure::ResearchPoints(_) => "Research points per week",
            Measure::BranchPoints(_, branch) => {
                return format!("{} points per week", branch_name(branch));
            }
            Measure::TechProgress(..) => "Research progress",
            Measure::Bureaucracy(_) => "Bureaucracy to spare",
            Measure::YardWork(_) => "Yard output per day",
            Measure::DesignStat(_, stat) => return self.design_stat_name(stat),
            Measure::Readiness(_) => "Readiness",
            Measure::NationalReadiness(_) => "Average military readiness",
            Measure::Upkeep(_, good) => return format!("Weekly {} upkeep", self.good(good)),
            Measure::Stores(_, good) => return format!("{} stores filled", self.good(good)),
            Measure::Range(_) => "Range on board, km",
            Measure::Power(_) | Measure::NationalPower(_) => "Fighting power",
            Measure::Strength(_) => "Strength left",
            Measure::Relations(_, other) => {
                return format!("Relations with {}", self.country(other));
            }
            Measure::PactAcceptance { country, pact, .. } => {
                let (country, pact) = (self.country(country), pact_name(pact));
                return format!("{pact} pact with {country}: signs from 0 on");
            }
            Measure::BlocWish { partner, pact, .. } => {
                let (partner, pact) = (self.country(partner), pact_name(pact));
                return format!("{pact} for {partner}: offers it from 0 on");
            }
            Measure::Threat { target, .. } => {
                return format!(
                    "Threat to {}: makes demands from 0 on",
                    self.country(target)
                );
            }
            Measure::Submission { country, .. } => {
                return format!("Demands of {}: gives in from 0 on", self.country(country));
            }
            Measure::DemandCost { demand, .. } => {
                return format!("{}: cost in points", self.demand(demand));
            }
            Measure::TreatyDays(_) => "Days left",
            Measure::PlayDays(_) => "Days until war",
            Measure::Standing(_) => "Standing among the powers, 0 to 100",
            Measure::Crisis(measure) => return self.crisis_measure(measure),
            Measure::Stake { demand, .. } => {
                return format!("{}: worth in points", self.demand(demand));
            }
            Measure::WarScore { war, side } => {
                let side = self.members(&self.snapshot.wars[war], side);
                return format!("War score of {side}, −100 to 100");
            }
            Measure::PeaceAcceptance { war, side } => {
                let side = self.members(&self.snapshot.wars[war], side);
                return format!("Peace without demands, for {side}: signs from 0 on");
            }
            Measure::OfferAcceptance { war, side } => {
                let side = self.members(&self.snapshot.wars[war], side);
                return format!("The peace offered to {side}: worth it from 0 on");
            }
            Measure::FrontPosition(id) => {
                let [_, far] = self.snapshot.fronts[id].ends;
                return format!("Way to {}", self.node(far));
            }
            Measure::FrontAdvance(id) => {
                let [_, far] = self.snapshot.fronts[id].ends;
                return format!("Advance per day toward {}", self.node(far));
            }
            Measure::FrontAttack { front, side } => {
                let front = &self.snapshot.fronts[front];
                return format!("Attack from {}", self.node(front.ends[side]));
            }
            Measure::FrontDefense { front, side } => {
                let front = &self.snapshot.fronts[front];
                return format!("Defense of {}", self.node(front.ends[side]));
            }
            Measure::Blockade(_) => "Closed by a blockade",
            Measure::ColonyProgress(_) => "Colony established",
            Measure::ColonyGrowth(_) => "Colony growth last month",
        };
        name.to_owned()
    }
}
