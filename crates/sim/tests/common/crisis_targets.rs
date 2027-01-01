//! The operator's target for crises from 1836 to 1914 on the small map if nobody is played (issue
//! #82, ADR-093). The `stability` tests and `cli --measure` share it, so that both mean the same by
//! a miss.

use std::ops::RangeInclusive;

/// Conflicts in a campaign on average, from the first demands on.
const AVERAGE: RangeInclusive<f64> = 2.0..=6.0;
/// The least campaigns that have one at all.
const WITH_ANY: f64 = 0.7;

/// What the campaigns with so many crises missed together.
pub fn missed(crises: &[usize]) -> Vec<String> {
    let campaigns = crises.len() as f64;
    let average = crises.iter().sum::<usize>() as f64 / campaigns;
    let with_any = crises.iter().filter(|crises| **crises > 0).count() as f64 / campaigns;
    let mut missed = Vec::new();
    if !AVERAGE.contains(&average) {
        missed.push(format!("{average:.1} crises in a campaign"));
    }
    if with_any < WITH_ANY {
        missed.push(format!("only {with_any:.2} of campaigns have a crisis"));
    }
    missed
}
