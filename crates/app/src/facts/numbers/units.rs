//! What each measure is counted in, and whether it carries a sign.

use defs::{CrisisMeasure, DesignStat, Measure, Rate};

#[derive(Clone, Copy, PartialEq)]
pub enum Unit {
    /// Whole pounds in a table.
    Pounds,
    /// Prices and wages, where pence matter.
    Pence,
    /// Goods, tons, and points.
    Amount,
    /// People, levels, days, and kilometers.
    Count,
    /// A share, shown in percent.
    Share,
}

pub fn stat_unit(stat: DesignStat) -> Unit {
    match stat {
        DesignStat::Soldiers => Unit::Count,
        _ => Unit::Amount,
    }
}

pub fn unit(measure: Measure) -> Unit {
    match measure {
        Measure::Wealth(_)
        | Measure::Treasury(_)
        | Measure::WeekNet(_)
        | Measure::WeekPosted(..)
        | Measure::YearNet(_)
        | Measure::YearPosted(..)
        | Measure::Debt(_)
        | Measure::Reserve(_)
        | Measure::Bonds { .. }
        | Measure::BondCost { .. }
        | Measure::Money(_)
        | Measure::Notes(_)
        | Measure::UnpaidWork(_)
        | Measure::LinkEarnings(_)
        | Measure::CompanyCash(_)
        | Measure::CompanyProfit(_)
        | Measure::CompanyTax(_)
        | Measure::CompanyWorth(_)
        | Measure::CharterFee(_) => Unit::Pounds,
        Measure::Price(..)
        | Measure::FreightCost(_)
        | Measure::CongestionSurcharge(_)
        | Measure::Wage(_) => Unit::Pence,
        Measure::Supply(..)
        | Measure::Demand(..)
        | Measure::Stock(..)
        | Measure::NetFlow(..)
        | Measure::Output(..)
        | Measure::LinkCapacity(_)
        | Measure::StandardOfLiving(_)
        | Measure::NodeStandardOfLiving(_)
        | Measure::AverageStandardOfLiving(_)
        | Measure::RealWage(_)
        | Measure::GroupRealWage(..)
        | Measure::GroupLiving(..)
        | Measure::Approval(..)
        | Measure::ResearchPoints(_)
        | Measure::BranchPoints(..)
        | Measure::Bureaucracy(_)
        | Measure::YardWork(_)
        | Measure::Power(_)
        | Measure::NationalPower(_)
        | Measure::Relations(..)
        | Measure::PactAcceptance { .. }
        | Measure::BlocWish { .. }
        | Measure::Threat { .. }
        | Measure::Submission { .. }
        | Measure::DemandCost { .. }
        | Measure::Standing(_)
        | Measure::Stake { .. }
        | Measure::Crisis(
            CrisisMeasure::PowerAt { .. }
            | CrisisMeasure::PowerOfSide { .. }
            | CrisisMeasure::Backing { .. }
            | CrisisMeasure::Settlement { .. }
            | CrisisMeasure::Offer { .. }
            | CrisisMeasure::Exhaustion { .. }
            | CrisisMeasure::Agreement { .. },
        )
        | Measure::WarScore { .. }
        | Measure::PeaceAcceptance { .. }
        | Measure::OfferAcceptance { .. }
        | Measure::FrontAttack { .. }
        | Measure::FrontDefense { .. }
        | Measure::Upkeep(..)
        | Measure::DebtYears(_) => Unit::Amount,
        Measure::DesignStat(_, stat) => stat_unit(stat),
        Measure::Rate(_, rate) => match rate {
            Rate::PortDues => Unit::Pence,
            Rate::Schools => Unit::Amount,
            _ => Unit::Share,
        },
        Measure::BuildingLevel(_)
        | Measure::Workers(_)
        | Measure::LinkLevel(_)
        | Measure::TransitDays(_)
        | Measure::Range(_)
        | Measure::PopSize(_)
        | Measure::TreatyDays(_)
        | Measure::PlayDays(_)
        | Measure::Crisis(CrisisMeasure::AnswerDays { .. })
        | Measure::Sites(_)
        | Measure::CharterDays(_)
        | Measure::Population(_) => Unit::Count,
        Measure::PriceOverNormal(..)
        | Measure::PriceIndex(_)
        | Measure::EquipmentCondition(_)
        | Measure::Progress(_)
        | Measure::Materials(_)
        | Measure::LinkLoad(_)
        | Measure::NationalFreightLoad(_)
        | Measure::Unemployment(_)
        | Measure::Support(..)
        | Measure::NationalUnemployment(_)
        | Measure::LivingBy(..)
        | Measure::InterestAsked(_)
        | Measure::BondInterest { .. }
        | Measure::NotesShare(_)
        | Measure::PricesPaid(_)
        | Measure::PricesWanted(_)
        | Measure::TariffRate { .. }
        | Measure::AverageTariff(..)
        | Measure::Clout(..)
        | Measure::Unrest(_)
        | Measure::TechProgress(..)
        | Measure::Readiness(_)
        | Measure::NationalReadiness(_)
        | Measure::Strength(_)
        | Measure::FrontPosition(_)
        | Measure::FrontAdvance(_)
        | Measure::Blockade(_)
        | Measure::ColonyProgress(_)
        | Measure::ColonyGrowth(_)
        | Measure::LinkCondition(_)
        | Measure::MarketShare(..)
        | Measure::HeldBack(..)
        | Measure::Stores(..) => Unit::Share,
    }
}

/// Whether a plus sign says something, because the measure can also be below zero.
pub fn is_signed(measure: Measure) -> bool {
    matches!(
        measure,
        Measure::PriceOverNormal(..)
            | Measure::PriceIndex(_)
            | Measure::NetFlow(..)
            | Measure::WeekNet(_)
            | Measure::YearNet(_)
            | Measure::Approval(..)
            | Measure::Bureaucracy(_)
            | Measure::Relations(..)
            | Measure::PactAcceptance { .. }
            | Measure::BlocWish { .. }
            | Measure::Threat { .. }
            | Measure::Submission { .. }
            | Measure::Crisis(
                CrisisMeasure::Backing { .. }
                    | CrisisMeasure::Settlement { .. }
                    | CrisisMeasure::Offer { .. }
                    | CrisisMeasure::Agreement { .. }
            )
            | Measure::WarScore { .. }
            | Measure::PeaceAcceptance { .. }
            | Measure::OfferAcceptance { .. }
            | Measure::FrontPosition(_)
            | Measure::FrontAdvance(_)
            | Measure::ColonyGrowth(_)
    )
}
