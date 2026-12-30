//! Figures of great powers and of conflicts.

use defs::{CrisisMeasure, Demands, Figure, Measure, WarPhase};
use sim::Overview;

use crate::figures::Detail;

pub(crate) fn measures(world: &Overview, all: &mut Vec<Measure>) {
    let state = world.state();
    let countries = state.countries.treasury.ids();
    all.extend(countries.map(Measure::Standing));
    let powers = world.great_powers();
    let mut add = |measure| all.push(Measure::Crisis(measure));
    for war in state.diplomacy.wars.ids() {
        let conflict = &state.diplomacy.wars[war];
        if matches!(conflict.phase, WarPhase::Fought { .. }) {
            add(CrisisMeasure::Exhaustion { war, side: 0 });
            add(CrisisMeasure::Exhaustion { war, side: 1 });
        }
        if conflict.phase.war_on().is_none() {
            continue;
        }
        for (side, ours) in conflict.sides.iter().enumerate() {
            add(CrisisMeasure::PowerOfSide { war, side });
            add(CrisisMeasure::Settlement { war, side });
            if conflict.sides[1 - side].offer.is_some() {
                add(CrisisMeasure::Offer { war, side });
            }
            for claim in &ours.claims {
                let demand = claim.demand;
                add(CrisisMeasure::Stake { war, side, demand });
            }
            for country in ours.members.iter().chain(&ours.called).copied() {
                add(CrisisMeasure::PowerAt { war, country });
            }
        }
        let called = conflict.sides.iter().flat_map(|side| &side.called);
        let mut free: Vec<_> = called.chain(&powers).copied().collect();
        free.sort_unstable();
        free.dedup();
        free.retain(|country| state.diplomacy.role_of(*country).is_none());
        for country in free {
            add(CrisisMeasure::PowerAt { war, country });
            for side in [0, 1] {
                add(CrisisMeasure::Backing { war, side, country });
            }
        }
        if conflict.deal.is_some() {
            add(CrisisMeasure::AnswerDays { war });
        }
        for country in conflict.deal.iter().flat_map(|deal| deal.waiting.clone()) {
            add(CrisisMeasure::Agreement { war, country });
        }
    }
}

pub(crate) fn figure(world: &Overview, measure: Measure, detail: Detail) -> Option<Figure> {
    let mut terms = Vec::new();
    let out = (detail == Detail::Terms).then_some(&mut terms);
    let value = match measure {
        Measure::Standing(country) => world.explain_standing(country, out),
        Measure::Crisis(measure) => match measure {
            CrisisMeasure::PowerAt { war, country } => world.explain_power_at(war, country, out),
            CrisisMeasure::PowerOfSide { war, side } => world.explain_power_of_side(war, side, out),
            CrisisMeasure::Backing { war, side, country } => {
                world.explain_backing(war, side, country, out)
            }
            CrisisMeasure::Settlement { war, side } => {
                world.explain_deal(war, side, &[Demands::default(); 2], out)
            }
            CrisisMeasure::Offer { war, side } => {
                let by = 1 - side;
                let offer = world.state().diplomacy.wars[war].sides[by].offer?;
                world.explain_deal(war, side, &offer.gains(by), out)
            }
            CrisisMeasure::Stake { war, side, demand } => {
                world.explain_stake(war, side, demand, out)
            }
            CrisisMeasure::AnswerDays { war } => {
                let deal = world.state().diplomacy.wars[war].deal.as_ref()?;
                return Some(crate::figures_diplomacy::days_until(world, deal.until));
            }
            CrisisMeasure::Exhaustion { war, side } => world.explain_exhaustion(war, side, out),
            CrisisMeasure::Agreement { war, country } => world.explain_agreement(war, country, out),
        },
        _ => return None,
    };
    Some(Figure { value, terms })
}
