//! Figures between countries: relations, treaties, plays, wars, fronts, blockades, and colonies.

use defs::{Cause, CountryId, Demands, Measure, Pact, Term, TreatyPhase, WarPhase};
use sim::Overview;

const SIDES: [usize; 2] = [0, 1];

pub(crate) fn measures(world: &Overview, all: &mut Vec<Measure>) {
    let (state, defs) = (world.state(), world.defs());
    for formation in state.forces.formations.node.ids() {
        all.extend([Measure::Power(formation), Measure::Strength(formation)]);
    }
    for country in state.countries.treasury.ids() {
        all.push(Measure::NationalPower(country));
        let others = state.countries.treasury.ids();
        for other in others.filter(|other| *other != country) {
            between(world, country, other, all);
        }
    }
    for country in state.countries.treasury.ids() {
        let others = state.countries.treasury.ids();
        for target in others.filter(|other| *other != country) {
            let demands = world.demandable(country, target).into_iter();
            all.extend(demands.map(|demand| Measure::DemandCost {
                country,
                target,
                demand,
            }));
        }
    }
    for treaty in state.diplomacy.treaties.ids() {
        if days_left(state.diplomacy.treaties[treaty].phase).is_some() {
            all.push(Measure::TreatyDays(treaty));
        }
    }
    for war in state.diplomacy.wars.ids() {
        let conflict = &state.diplomacy.wars[war];
        match conflict.phase {
            WarPhase::Play { .. } | WarPhase::Conference { .. } if conflict.deal.is_none() => {
                all.push(Measure::PlayDays(war));
            }
            WarPhase::Play { .. } | WarPhase::Conference { .. } => {}
            WarPhase::Fought { .. } => {
                for side in SIDES {
                    all.extend([
                        Measure::WarScore { war, side },
                        Measure::PeaceAcceptance { war, side },
                    ]);
                    if conflict.sides[1 - side].offer.is_some() {
                        all.push(Measure::OfferAcceptance { war, side });
                    }
                }
            }
            WarPhase::Over => {}
        }
    }
    let fronts = &state.diplomacy.fronts;
    for front in fronts.ids().filter(|front| fronts[*front].open) {
        all.extend([Measure::FrontPosition(front), Measure::FrontAdvance(front)]);
        for side in SIDES {
            all.extend([
                Measure::FrontAttack { front, side },
                Measure::FrontDefense { front, side },
            ]);
        }
    }
    let sea = |link: &defs::LinkId| defs.link_modes[defs.scenario.links[*link].mode].sea;
    let lanes = state.links.level.ids().filter(sea);
    all.extend(lanes.map(Measure::Blockade));
    for node in state.nodes.owner.ids() {
        if state.nodes.colony[node].is_some() {
            all.extend([Measure::ColonyProgress(node), Measure::ColonyGrowth(node)]);
        }
    }
}

fn between(world: &Overview, country: CountryId, other: CountryId, all: &mut Vec<Measure>) {
    all.push(Measure::Relations(country, other));
    let partner = other;
    let possible = Pact::ALL.into_iter();
    for pact in possible.filter(|pact| world.could_agree(country, partner, *pact)) {
        all.push(Measure::PactAcceptance {
            country,
            partner,
            pact,
        });
        if pact.has_leader() {
            all.push(Measure::BlocWish {
                country,
                partner,
                pact,
            });
        }
    }
    let target = other;
    all.extend([
        Measure::Threat { country, target },
        Measure::Submission { country, target },
    ]);
}

/// The day on which a proposal lapses or a treaty runs out.
fn days_left(phase: TreatyPhase) -> Option<u64> {
    match phase {
        TreatyPhase::Proposed { until } => Some(until),
        TreatyPhase::InForce { until } => until,
        TreatyPhase::Over => None,
    }
}

pub(crate) fn explain(world: &Overview, measure: Measure, terms: &mut Vec<Term>) -> Option<f64> {
    let state = world.state();
    let (treaties, wars) = (&state.diplomacy.treaties, &state.diplomacy.wars);
    let none = Demands::default();
    let out = Some(&mut *terms);
    let value = match measure {
        Measure::Power(formation) => world.explain_power(formation, out),
        Measure::Strength(formation) => single(
            Cause::AsSet,
            state.forces.formations.strength[formation],
            terms,
        ),
        Measure::Relations(a, b) => world.explain_relations(a, b, out),
        Measure::NationalPower(country) => world.explain_national_power(country, out),
        Measure::PactAcceptance {
            country,
            partner,
            pact,
        } => world.explain_treaty_acceptance(country, partner, pact, out),
        Measure::BlocWish {
            country,
            partner,
            pact,
        } => world.explain_bloc_wish(country, partner, pact, out),
        Measure::Threat { country, target } => world.explain_threat(country, target, out),
        Measure::Submission { country, target } => {
            world.explain_submission(country, target, &none, out)
        }
        Measure::DemandCost {
            country,
            target,
            demand,
        } => world.explain_demand_cost(country, target, demand, out),
        Measure::TreatyDays(treaty) => days_until(world, days_left(treaties[treaty].phase)?, terms),
        Measure::PlayDays(war) => days_until(world, wars[war].phase.war_on()?, terms),
        Measure::WarScore { war, side } => {
            let first = terms.len();
            let score = world.explain_war_score(war, Some(&mut *terms));
            for_side(side, score, &mut terms[first..])
        }
        Measure::PeaceAcceptance { war, side } => {
            world.explain_peace_acceptance(war, side, &none, out)
        }
        Measure::OfferAcceptance { war, side } => {
            let offer = wars[war].sides[1 - side].offer?;
            world.explain_peace_acceptance(war, side, &offer.asks, out)
        }
        Measure::FrontPosition(front) => {
            single(Cause::AsSet, state.diplomacy.fronts[front].position, terms)
        }
        Measure::FrontAdvance(front) => world.explain_advance(front, out),
        Measure::FrontAttack { front, side } => world.explain_attack(front, side, out),
        Measure::FrontDefense { front, side } => world.explain_defense(front, side, out),
        Measure::Blockade(lane) => world.explain_blockade(lane, out),
        Measure::ColonyProgress(node) => world.explain_colony_progress(node, out),
        Measure::ColonyGrowth(node) => world.explain_colony_growth(node, out),
        _ => return None,
    };
    Some(value)
}

/// The simulation keeps the score of the side that made the demands. The other side's is its
/// opposite, line by line.
fn for_side(side: usize, score: f64, terms: &mut [Term]) -> f64 {
    if side == 0 {
        return score;
    }
    for term in terms {
        term.amount = -term.amount;
    }
    -score
}

pub(crate) fn days_until(world: &Overview, day: u64, terms: &mut Vec<Term>) -> f64 {
    let days = day.saturating_sub(world.state().days_elapsed);
    single(Cause::DaysLeft, days as f64, terms)
}

fn single(cause: Cause, amount: f64, terms: &mut Vec<Term>) -> f64 {
    terms.push(Term {
        cause,
        factor: None,
        amount,
    });
    amount
}
