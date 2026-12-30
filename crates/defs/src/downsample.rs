//! What becomes of each measure when thirteen weeks of history turn into one quarter.

use crate::Measure;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Downsample {
    /// Made, moved, earned, or paid within a week: the quarter has all of it.
    Sum,
    /// How high, dear, busy, or willing something was that week: the quarter has the average.
    Mean,
    /// What there was, was done, or was decided when the week ended: the quarter ends with it too.
    Last,
}

impl Measure {
    pub fn downsample(self) -> Downsample {
        match self {
            Self::NetFlow(..)
            | Self::Output(..)
            | Self::LinkEarnings(_)
            | Self::UnpaidWork(_)
            | Self::WeekNet(_)
            | Self::WeekPosted(..)
            | Self::ResearchPoints(_)
            | Self::BranchPoints(..)
            | Self::CompanyProfit(_)
            | Self::CompanyTax(_) => Downsample::Sum,

            // What was not sold is offered again a week later, and what was not delivered is
            // ordered again, so a sum would count it twice.
            Self::Supply(..) | Self::Demand(..) => Downsample::Mean,
            Self::Price(..)
            | Self::PriceOverNormal(..)
            | Self::Workers(_)
            | Self::LinkLoad(_)
            | Self::FreightCost(_)
            | Self::CongestionSurcharge(_)
            | Self::StandardOfLiving(_)
            | Self::Wage(_)
            | Self::Unemployment(_)
            | Self::Support(..)
            | Self::RealWage(_)
            | Self::NodeStandardOfLiving(_)
            | Self::AverageStandardOfLiving(_)
            | Self::NationalUnemployment(_)
            | Self::LivingBy(..)
            | Self::PriceIndex(_)
            | Self::NationalFreightLoad(_)
            | Self::InterestAsked(_)
            | Self::PricesPaid(_)
            | Self::PricesWanted(_)
            | Self::Clout(..)
            | Self::Approval(..)
            | Self::GroupRealWage(..)
            | Self::GroupLiving(..)
            | Self::Unrest(_)
            | Self::MarketShare(..)
            | Self::HeldBack(..)
            | Self::YardWork(_)
            | Self::Readiness(_)
            | Self::NationalReadiness(_)
            | Self::Upkeep(..)
            | Self::PactAcceptance { .. }
            | Self::BlocWish { .. }
            | Self::Threat { .. }
            | Self::Submission { .. }
            | Self::DemandCost { .. }
            | Self::Standing(_)
            | Self::Crisis(_)
            | Self::Stake { .. }
            | Self::PeaceAcceptance { .. }
            | Self::OfferAcceptance { .. }
            | Self::FrontAdvance(_)
            | Self::FrontAttack { .. }
            | Self::FrontDefense { .. }
            | Self::Blockade(_) => Downsample::Mean,

            // Each week of these already covers a whole year or month.
            Self::YearNet(_) | Self::YearPosted(..) | Self::ColonyGrowth(_) => Downsample::Last,
            Self::Stock(..)
            | Self::BuildingLevel(_)
            | Self::EquipmentCondition(_)
            | Self::Progress(_)
            | Self::Materials(_)
            | Self::LinkLevel(_)
            | Self::LinkCapacity(_)
            | Self::TransitDays(_)
            | Self::LinkCondition(_)
            | Self::PopSize(_)
            | Self::Wealth(_)
            | Self::Population(_)
            | Self::Treasury(_)
            | Self::Debt(_)
            | Self::DebtYears(_)
            | Self::Reserve(_)
            | Self::Bonds { .. }
            | Self::BondInterest { .. }
            | Self::BondCost { .. }
            | Self::Money(_)
            | Self::Notes(_)
            | Self::NotesShare(_)
            | Self::Rate(..)
            | Self::TariffRate { .. }
            | Self::AverageTariff(..)
            | Self::TechProgress(..)
            | Self::Bureaucracy(_)
            | Self::Sites(_)
            | Self::CompanyCash(_)
            | Self::CompanyWorth(_)
            | Self::CharterFee(_)
            | Self::CharterDays(_)
            | Self::DesignStat(..)
            | Self::Stores(..)
            | Self::Range(_)
            | Self::Power(_)
            | Self::Strength(_)
            | Self::Relations(..)
            | Self::NationalPower(_)
            | Self::TreatyDays(_)
            | Self::PlayDays(_)
            | Self::WarScore { .. }
            | Self::FrontPosition(_)
            | Self::ColonyProgress(_) => Downsample::Last,
        }
    }
}
