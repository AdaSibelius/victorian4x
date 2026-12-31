//! Digits of every measure: rounded for reading in a table, to a hundredth in the Inspector.

use defs::{CrisisMeasure, DesignStat, Measure, Rate};

#[derive(Clone, Copy, PartialEq)]
enum Unit {
    /// Whole pounds in a table.
    Pounds,
    /// Prices and wages, where pence matter.
    Pence,
    /// Goods, tons, and points.
    Amount,
    /// People, levels, and days.
    Count,
    /// A share, shown in percent.
    Share,
}

fn stat_unit(stat: DesignStat) -> Unit {
    match stat {
        DesignStat::Soldiers => Unit::Count,
        _ => Unit::Amount,
    }
}

fn unit(measure: Measure) -> Unit {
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
        | Measure::DebtYears(_)
        | Measure::Range(_) => Unit::Amount,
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

/// Rounded for reading at a glance.
pub fn rounded(measure: Measure, value: f64) -> String {
    let unit = unit(measure);
    let decimals = match unit {
        Unit::Pounds | Unit::Count => 0,
        Unit::Pence => 2,
        Unit::Amount | Unit::Share => 1,
    };
    let signed = matches!(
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
    );
    write(unit, value, decimals, signed)
}

/// To a hundredth, as precise as derivations promise to be.
pub fn exact(measure: Measure, value: f64) -> String {
    write(unit(measure), value, 2, false)
}

/// The amount of one term of a measure.
pub fn change(measure: Measure, amount: f64) -> String {
    write(unit(measure), amount, 2, true)
}

pub fn stat_rounded(stat: DesignStat, value: f64) -> String {
    let unit = stat_unit(stat);
    let decimals = if unit == Unit::Count { 0 } else { 1 };
    write(unit, value, decimals, false)
}

pub fn stat_exact(stat: DesignStat, value: f64) -> String {
    write(stat_unit(stat), value, 2, false)
}

pub fn stat_change(stat: DesignStat, amount: f64) -> String {
    write(stat_unit(stat), amount, 2, true)
}

fn write(unit: Unit, value: f64, decimals: usize, signed: bool) -> String {
    let value = if unit == Unit::Share {
        value * 100.0
    } else {
        value
    };
    let digits = format!("{:.decimals$}", value.abs());
    let is_zero = digits.bytes().all(|byte| matches!(byte, b'0' | b'.'));
    let sign = match value {
        _ if is_zero => "",
        value if value < 0.0 => "−",
        _ if signed => "+",
        _ => "",
    };
    let pound = match unit {
        Unit::Pounds | Unit::Pence => "£",
        _ => "",
    };
    let percent = if unit == Unit::Share { "%" } else { "" };
    format!("{sign}{pound}{}{percent}", with_thousands(&digits))
}

/// A total that is no [`Measure`], such as how many alerts there are.
pub fn count(total: f64) -> String {
    with_thousands(&format!("{total:.0}"))
}

/// How many there are of something, by its names for one and for several.
pub fn amount(some: usize, [one, more]: [&str; 2]) -> String {
    let noun = if some == 1 { one } else { more };
    format!("{} {noun}", count(some as f64))
}

fn with_thousands(digits: &str) -> String {
    let whole = digits.find('.').unwrap_or(digits.len());
    let mut text = String::with_capacity(digits.len() + whole / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && index < whole && (whole - index).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

#[cfg(test)]
mod tests {
    use defs::{CountryId, GoodId, NodeId, PopId};

    use super::*;

    #[test]
    fn numbers_carry_their_unit_sign_and_thousands() {
        let treasury = Measure::Treasury(CountryId(0));
        assert_eq!(rounded(treasury, 1_234_567.8), "£1,234,568");
        assert_eq!(exact(treasury, -1234.5), "−£1,234.50");
        assert_eq!(change(treasury, 999.996), "+£1,000.00");
        let (node, good) = (NodeId(0), GoodId(0));
        assert_eq!(rounded(Measure::Price(node, good), 100.0), "£100.00");
        assert_eq!(
            rounded(Measure::PriceOverNormal(node, good), 0.375),
            "+37.5%"
        );
        assert_eq!(rounded(Measure::PopSize(PopId(0)), 1000.0), "1,000");
    }

    #[test]
    fn nothing_is_never_shown_as_minus_nothing() {
        let flow = Measure::NetFlow(NodeId(0), GoodId(0));
        assert_eq!(rounded(flow, -0.01), "0.0");
        assert_eq!(rounded(flow, 0.0), "0.0");
        assert_eq!(rounded(flow, -0.06), "−0.1");
    }
}
