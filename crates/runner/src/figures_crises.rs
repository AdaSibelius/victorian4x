//! Figures of great powers and of conflicts.

use defs::{CrisisMeasure, Demands, Figure, Measure, WarPhase};
use sim::Overview;

use crate::figures::Detail;

pub(crate) fn measures(world: &Overview, all: &mut Vec<Measure>) {
    let state = world.state();
    let countries = state.countries.treasury.ids();
    all.extend(countries.map(Measure::Standing));
    let powers = world.great_powers();
    for war in state.diplomacy.wars.ids() {
        let conflict = &state.diplomacy.wars[war];
        if matches!(conflict.phase, WarPhase::Fought { .. }) {
            for leader in conflict.sides.iter().map(|side| side.leader()) {
                all.push(Measure::Crisis(CrisisMeasure::Exhaustion { war, leader }));
            }
        }
        if conflict.phase.war_on().is_none() {
            continue;
        }
        for (side, ours) in conflict.sides.iter().enumerate() {
            let leader = ours.leader();
            all.push(Measure::Crisis(CrisisMeasure::PowerOfSide { war, leader }));
            all.push(Measure::Crisis(CrisisMeasure::Settlement { war, leader }));
            if conflict.sides[1 - side].offer.is_some() {
                all.push(Measure::Crisis(CrisisMeasure::Offer { war, leader }));
            }
            for claim in &ours.claims {
                let demand = claim.demand;
                all.push(Measure::Stake {
                    war,
                    leader,
                    demand,
                });
            }
            for country in ours.members.iter().chain(&ours.called).copied() {
                all.push(Measure::Crisis(CrisisMeasure::PowerAt { war, country }));
            }
        }
        let called = conflict.sides.iter().flat_map(|side| &side.called);
        let mut free: Vec<_> = called.chain(&powers).copied().collect();
        free.sort_unstable();
        free.dedup();
        free.retain(|country| state.diplomacy.role_of(*country).is_none());
        for country in free {
            all.push(Measure::Crisis(CrisisMeasure::PowerAt { war, country }));
            for leader in conflict.sides.iter().map(|side| side.leader()) {
                all.push(Measure::Crisis(CrisisMeasure::Backing {
                    war,
                    leader,
                    country,
                }));
            }
        }
        if conflict.deal.is_some() {
            all.push(Measure::Crisis(CrisisMeasure::AnswerDays { war }));
        }
        for country in conflict.deal.iter().flat_map(|deal| deal.waiting.clone()) {
            all.push(Measure::Crisis(CrisisMeasure::Agreement { war, country }));
        }
    }
}

pub(crate) fn figure(world: &Overview, measure: Measure, detail: Detail) -> Option<Figure> {
    let side_of = |war, country| world.state().diplomacy.wars[war].side_of(country);
    let mut terms = Vec::new();
    let out = (detail == Detail::Terms).then_some(&mut terms);
    let value = match measure {
        Measure::Standing(country) => world.explain_standing(country, out),
        Measure::Stake {
            war,
            leader,
            demand,
        } => world.explain_stake(war, side_of(war, leader)?, demand, out),
        Measure::Crisis(measure) => match measure {
            CrisisMeasure::PowerAt { war, country } => world.explain_power_at(war, country, out),
            CrisisMeasure::PowerOfSide { war, leader } => {
                world.explain_power_of_side(war, side_of(war, leader)?, out)
            }
            CrisisMeasure::Backing {
                war,
                leader,
                country,
            } => world.explain_backing(war, side_of(war, leader)?, country, out),
            CrisisMeasure::Settlement { war, leader } => {
                world.explain_deal(war, side_of(war, leader)?, &[Demands::default(); 2], out)
            }
            CrisisMeasure::Offer { war, leader } => {
                let side = side_of(war, leader)?;
                let by = 1 - side;
                let offer = world.state().diplomacy.wars[war].sides[by].offer?;
                world.explain_deal(war, side, &offer.gains(by), out)
            }
            CrisisMeasure::AnswerDays { war } => {
                let deal = world.state().diplomacy.wars[war].deal.as_ref()?;
                return Some(crate::figures_diplomacy::days_until(world, deal.until));
            }
            CrisisMeasure::Exhaustion { war, leader } => {
                world.explain_exhaustion(war, side_of(war, leader)?, out)
            }
            CrisisMeasure::Agreement { war, country } => world.explain_agreement(war, country, out),
        },
        _ => return None,
    };
    Some(Figure { value, terms })
}
