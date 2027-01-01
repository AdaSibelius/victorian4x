//! The targets that many campaigns have to meet together.

use std::collections::BTreeMap;

use super::budget_targets::{
    self, beyond_limits, missed_on_average, too_many_miss, Results, PERIODS, PLAYED,
};
use super::crisis_targets;

/// What counts of one campaign.
pub struct Outcome<'a> {
    pub played: &'a str,
    pub seed: u64,
    pub results: &'a Results,
    pub crises: usize,
}

/// What they missed, by who was played, and under `all` what those of all cases missed together.
/// Those without targets, and those that cover no period of them, are left out.
pub fn missed(outcomes: &[Outcome]) -> BTreeMap<String, Vec<String>> {
    let mut cases: BTreeMap<&str, Vec<&Outcome>> = BTreeMap::new();
    for outcome in outcomes.iter().filter(|one| !one.results.is_empty()) {
        cases.entry(outcome.played).or_default().push(outcome);
    }
    let of_case = |(played, outcomes): (&&str, &Vec<&Outcome>)| {
        let results: Vec<Results> = outcomes.iter().map(|one| one.results.clone()).collect();
        let mut missed = missed_on_average(&results);
        for outcome in outcomes {
            let beyond = beyond_limits(played, outcome.results).into_iter();
            missed.extend(beyond.map(|what| format!("seed {}: {what}", outcome.seed)));
        }
        let whole = results[0].len() == PERIODS.len() - 1;
        if *played == "nobody" && whole {
            let crises: Vec<usize> = outcomes.iter().map(|one| one.crises).collect();
            missed.extend(crisis_targets::missed(&crises));
        }
        ((*played).to_owned(), missed)
    };
    let mut missed: BTreeMap<String, Vec<String>> = cases.iter().map(of_case).collect();
    if PLAYED.iter().all(|played| cases.contains_key(played)) {
        let all: Vec<&&Outcome> = cases.values().flatten().collect();
        let misses = all
            .iter()
            .filter(|one| !budget_targets::missed(one.results).is_empty());
        let (misses, all) = (misses.count(), all.len());
        let too_many = too_many_miss(misses, all);
        let named = too_many.then(|| format!("{misses} of {all} miss a target of their own"));
        missed.insert("all".into(), named.into_iter().collect());
    }
    missed
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Within every target.
    const SOUND: [f64; 4] = [13.0, 1.0, 0.03, 0.9];

    /// What is missed by twenty seeds of each case, sound but for the debts of Prussia from 1906 on
    /// and for crises.
    fn judge(
        debt: impl Fn(&str, u64) -> f64,
        crises: impl Fn(u64) -> usize,
    ) -> BTreeMap<String, Vec<String>> {
        let seeds = PLAYED
            .iter()
            .flat_map(|played| (0..20).map(move |seed| (*played, seed)));
        let campaigns = seeds.map(|(played, seed)| {
            let mut results: Results = vec![[SOUND; 3]; 3];
            results[2][2][1] = debt(played, seed);
            (played, seed, results)
        });
        let campaigns: Vec<_> = campaigns.collect();
        let outcomes = campaigns.iter().map(|(played, seed, results)| Outcome {
            played,
            seed: *seed,
            results,
            crises: crises(*seed),
        });
        let mut missed = missed(&outcomes.collect::<Vec<_>>());
        assert_eq!(missed.len(), PLAYED.len() + 1, "each case, and all of them");
        missed.retain(|_, missed| !missed.is_empty());
        missed
    }

    fn named(key: &str, missed: &str) -> BTreeMap<String, Vec<String>> {
        [(key.to_owned(), vec![missed.to_owned()])].into()
    }

    // The bounds are those of ADR-093 and ADR-094: 1.3 years on average, 1.5 in a campaign of which 4
    // of 80 may miss it, 4.5 at most, and 2 to 6 crises in 70% of campaigns.
    #[test]
    fn what_many_campaigns_miss_together_is_named_by_case() {
        assert!(judge(|_, _| 1.0, |_| 3).is_empty());
        let average = judge(
            |played, _| if played == "france" { 1.4 } else { 1.0 },
            |_| 3,
        );
        let words = "1906-1914 prussia: 1.400 years of revenue owed";
        assert_eq!(average, named("france", words));

        let one = |case: &'static str| {
            move |played: &str, seed| {
                if (played, seed) == (case, 7) {
                    4.6
                } else {
                    1.0
                }
            }
        };
        let words = "seed 7: prussia from 1906 on: 4.60 years of revenue owed, 0.030 of it spent on interest";
        assert_eq!(judge(one("nobody"), |_| 3), named("nobody", words));
        assert!(
            judge(one("prussia"), |_| 3).is_empty(),
            "it never acts there"
        );
    }

    #[test]
    fn a_few_campaigns_may_miss_their_own_targets() {
        let some = |most: u64| {
            move |played: &str, seed| {
                if played == "britain" && seed < most {
                    1.6
                } else {
                    1.0
                }
            }
        };
        assert!(judge(some(4), |_| 3).is_empty());
        let words = "5 of 80 miss a target of their own";
        assert_eq!(judge(some(5), |_| 3), named("all", words));
    }

    #[test]
    fn crises_count_if_nobody_is_played() {
        let sound = |_: &str, _| 1.0;
        let words = "1.0 crises in a campaign";
        assert_eq!(judge(sound, |_| 1), named("nobody", words));
        let words = "only 0.65 of campaigns have a crisis";
        assert_eq!(
            judge(sound, |seed| if seed < 13 { 4 } else { 0 }),
            named("nobody", words)
        );
    }
}
