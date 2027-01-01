//! The targets that all campaigns with the same player have to meet together.

use std::collections::BTreeMap;

use super::budget_targets::{beyond_limits, missed_on_average, Results, PERIODS};
use super::campaign::Campaign;
use super::crisis_targets;

/// What they missed, by who was played. Those without targets, and those that cover no period of
/// them, are left out.
pub fn missed(campaigns: &[Campaign]) -> BTreeMap<String, Vec<String>> {
    let mut groups: BTreeMap<&str, Vec<&Campaign>> = BTreeMap::new();
    for campaign in campaigns.iter().filter(|one| !one.results.is_empty()) {
        groups.entry(&campaign.played).or_default().push(campaign);
    }
    let missed = groups.into_iter().map(|(played, campaigns)| {
        let results: Vec<Results> = campaigns.iter().map(|one| one.results.clone()).collect();
        let mut missed = missed_on_average(&results);
        for campaign in &campaigns {
            let beyond = beyond_limits(played, &campaign.results).into_iter();
            missed.extend(beyond.map(|what| format!("seed {}: {what}", campaign.seed)));
        }
        let whole = results[0].len() == PERIODS.len() - 1;
        if played == "nobody" && whole {
            let crises: Vec<usize> = campaigns.iter().map(|one| one.crises.len()).collect();
            missed.extend(crisis_targets::missed(&crises));
        }
        (played.to_owned(), missed)
    });
    missed.collect()
}
