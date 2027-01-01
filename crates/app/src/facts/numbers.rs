//! Digits of every measure: rounded for reading in a table, to a hundredth in the Inspector.

mod units;

use defs::{DesignStat, Measure};

use units::{is_signed, stat_unit, unit, Unit};

/// Rounded for reading at a glance.
pub fn rounded(measure: Measure, value: f64) -> String {
    let unit = unit(measure);
    let decimals = match unit {
        Unit::Pounds | Unit::Count => 0,
        Unit::Pence => 2,
        Unit::Amount | Unit::Share => 1,
    };
    write(unit, value, decimals, is_signed(measure))
}

/// What a number is divided by, what then stands behind it, and its most decimals.
type Scale = (f64, &'static str, usize);
const LARGE: [Scale; 4] = [(1.0, "", 0), (1e3, "k", 2), (1e6, "M", 2), (1e9, "bn", 2)];

/// No more than three digits, for the top bar. Only a count of a thousand or more needs four.
pub fn short(measure: Measure, value: f64) -> String {
    let unit = unit(measure);
    let scales: &[Scale] = match unit {
        Unit::Pounds => &LARGE,
        _ => &[(1.0, "", 1)],
    };
    scaled(unit, value, is_signed(measure), scales)
}

/// The same for a total that is no [`Measure`], such as the people of a country before a campaign.
pub fn short_count(total: f64) -> String {
    scaled(Unit::Count, total, false, &LARGE)
}

fn scaled(unit: Unit, value: f64, signed: bool, scales: &[Scale]) -> String {
    let shown = if unit == Unit::Share { 100.0 } else { 1.0 };
    let digits = |scale: f64, decimals: usize| {
        let text = format!("{:.decimals$}", (value * shown / scale).abs());
        text.bytes().filter(u8::is_ascii_digit).count()
    };
    let mut forms = scales.iter().flat_map(|(scale, suffix, most)| {
        let forms = (0..=*most).rev();
        forms.map(move |decimals| (*scale, *suffix, decimals))
    });
    let found = forms.find(|(scale, _, decimals)| digits(*scale, *decimals) <= 3);
    let (scale, suffix, decimals) = found.unwrap_or((1.0, "", 0));
    let text = write(unit, value / scale, decimals, signed);
    format!("{text}{suffix}")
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
    fn short_numbers_have_three_digits() {
        let treasury = |value| short(Measure::Treasury(CountryId(0)), value);
        assert_eq!(treasury(553_210.0), "£553k");
        assert_eq!(treasury(-12_649.0), "−£12.6k");
        assert_eq!(treasury(-12_600_000.0), "−£12.6M");
        assert_eq!(treasury(850.4), "£850");
        // Rounding must not make a fourth digit.
        assert_eq!(treasury(999_600.0), "£1.00M");
        assert_eq!(treasury(999.6), "£1.00k");
        assert_eq!(short_count(4_323_081.0), "4.32M");
        assert_eq!(short_count(3_298.0), "3.30k");
        let bureaucracy = |value| short(Measure::Bureaucracy(CountryId(0)), value);
        assert_eq!(bureaucracy(-578.6), "−579");
        assert_eq!(bureaucracy(-1234.4), "−1,234");
        assert_eq!(bureaucracy(5.64), "+5.6");
        let prices = |value| short(Measure::PriceIndex(CountryId(0)), value);
        assert_eq!(prices(0.116), "+11.6%");
        assert_eq!(prices(0.9996), "+100%");
        assert_eq!(prices(0.0), "0.0%");
    }

    #[test]
    fn nothing_is_never_shown_as_minus_nothing() {
        let flow = Measure::NetFlow(NodeId(0), GoodId(0));
        assert_eq!(rounded(flow, -0.01), "0.0");
        assert_eq!(rounded(flow, 0.0), "0.0");
        assert_eq!(rounded(flow, -0.06), "−0.1");
    }
}
