//! The operator's target for crises on the small map if nobody is played (issue #82, ADR-093). The
//! campaigns are those of `budgets`.

#[path = "../common/crisis_targets.rs"]
mod crisis_targets;

use crate::budgets;

pub fn check() {
    let crises: Vec<usize> = (0..budgets::SEEDS)
        .map(|seed| budgets::campaign("nobody", seed).crises)
        .collect();
    let missed = crisis_targets::missed(&crises);
    assert!(missed.is_empty(), "{missed:?}, by seed: {crises:?}");
}
