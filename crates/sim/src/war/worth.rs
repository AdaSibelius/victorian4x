//! What a conflict is worth to those in it and to those who could join, in points.

use defs::{Cause, Concert, CountryId, Defs, Demand, Demands, Term, WarId};

use super::peace::payer;
use super::pressure::{explain_submission_in, Standoff};
use super::reach::Reach;
use super::score::{explain_cost, share_of_people};
use crate::diplomacy::explain_relations;
use crate::explain::Sum;
use crate::state::State;

/// What stands to be won and lost in a conflict, and how likely each side is to win it.
pub(crate) struct Stakes {
    /// What granting each demand of a side costs the other one.
    demands: [Vec<(Demand, f64)>; 2],
    /// From 0 to 1, for each side.
    odds: [f64; 2],
    cost_of_war: f64,
}

impl Stakes {
    pub(crate) fn new(state: &State, defs: &Defs, reach: &Reach, war: WarId) -> Self {
        let conflict = &state.diplomacy.wars[war];
        let demands = [0, 1].map(|side: usize| {
            let claims = conflict.sides[side].claims.iter().map(|claim| claim.demand);
            let cost = |demand| explain_stake(state, defs, (war, side), demand, None);
            claims.map(|demand| (demand, cost(demand))).collect()
        });
        let power = [0, 1].map(|side| explain_power_of_side(state, defs, reach, war, side, None));
        let all = power[0] + power[1];
        let odds = power.map(|power| if all > 0.0 { power / all } else { 0.5 });
        Self {
            demands,
            odds,
            cost_of_war: defs.ai.crises.cost_of_war,
        }
    }

    /// How much better a side does if each one `gains` this than if they fight. From 0 on, its
    /// leader signs.
    pub(crate) fn explain(
        &self,
        side: usize,
        gains: &[Demands; 2],
        mut out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let mut sum = Sum::new(out.take());
        sum.add(Cause::Concert(Concert::CostOfWar), self.cost_of_war);
        for (by, sign) in [(side, 1.0), (1 - side, -1.0)] {
            for (demand, cost) in &self.demands[by] {
                if gains[by].contains(*demand) {
                    sum.add(Cause::Concert(Concert::Signed(*demand)), sign * cost);
                }
                let fought = -sign * self.odds[by] * cost;
                sum.add(Cause::Concert(Concert::IfFought(*demand)), fought);
            }
        }
        sum.total()
    }

    /// Of all deals that the other side would sign, the one that is worth the most to this one, if
    /// it is worth signing at all.
    pub(crate) fn best_deal(&self, side: usize) -> Option<[Demands; 2]> {
        let all = self.demands.iter().enumerate();
        let all: Vec<(usize, Demand)> = all
            .flat_map(|(by, demands)| demands.iter().map(move |(demand, _)| (by, *demand)))
            .collect();
        let deals = (0..1_u32 << all.len()).map(|picked| {
            [0, 1].map(|by| {
                let chosen = all.iter().enumerate();
                let chosen = chosen.filter(|(at, (of, _))| *of == by && picked & (1 << at) != 0);
                let chosen: Vec<Demand> = chosen.map(|(_, (_, demand))| *demand).collect();
                Demands::new(&chosen).expect("I2: no side has more claims than fit")
            })
        });
        let signed = deals.filter(|gains| self.explain(1 - side, gains, None) >= 0.0);
        let ranked = signed.map(|gains| (self.explain(side, &gains, None), gains));
        let best = ranked.max_by(|(a, _), (b, _)| a.total_cmp(b));
        best.filter(|(worth, _)| *worth >= 0.0)
            .map(|(_, gains)| gains)
    }
}

/// Points that granting a demand of one side costs the other one.
pub(crate) fn explain_stake(
    state: &State,
    defs: &Defs,
    (war, side): (WarId, usize),
    demand: Demand,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let payers = &state.diplomacy.wars[war].sides[1 - side].members;
    explain_cost(
        defs,
        demand,
        |node| share_of_people(state, node, payers),
        out,
    )
}

/// Fighting power that a country can bring to where a conflict is.
pub(crate) fn explain_power_at(
    state: &State,
    defs: &Defs,
    reach: &Reach,
    war: WarId,
    country: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let leaders = [0, 1].map(|side: usize| state.diplomacy.wars[war].sides[side].leader());
    let theater = reach.theater(state, defs, leaders);
    reach.explain_power(defs, country, theater, out)
}

/// The same for all members of a side.
pub(crate) fn explain_power_of_side(
    state: &State,
    defs: &Defs,
    reach: &Reach,
    war: WarId,
    side: usize,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut sum = Sum::new(out);
    for member in &state.diplomacy.wars[war].sides[side].members {
        let power = explain_power_at(state, defs, reach, war, *member, None);
        sum.add(Cause::Concert(Concert::PowerOf(*member)), power);
    }
    sum.total()
}

/// How much `country` wants to take a side in a conflict that has not come to war. From 0 on, it
/// does.
pub(crate) fn explain_backing(
    state: &State,
    defs: &Defs,
    reach: &Reach,
    country: CountryId,
    (war, side): (WarId, usize),
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let rules = &defs.ai.crises;
    let sides = &state.diplomacy.wars[war].sides;
    let leaders = [sides[0].leader(), sides[1].leader()];
    let mut sum = Sum::new(out);
    let [ours, theirs] =
        [side, 1 - side].map(|side| explain_relations(state, defs, country, leaders[side], None));
    let preferred = rules.relations_weight * (ours - theirs);
    sum.add(Cause::Concert(Concert::BetterRelations), preferred);
    if sides[side].called.contains(&country) {
        sum.add(Cause::Concert(Concert::CalledByAlly), rules.ally_duty);
    }
    let [ours, theirs] =
        [side, 1 - side].map(|side| explain_power_of_side(state, defs, reach, war, side, None));
    let advantage = |ours: f64| {
        let all = ours + theirs;
        if all > 0.0 {
            (ours - theirs) / all
        } else {
            0.0
        }
    };
    let balance = -rules.balance_weight * advantage(ours);
    sum.add(Cause::Concert(Concert::BalanceOfPower), balance);
    let with_us = ours + explain_power_at(state, defs, reach, war, country, None);
    let strength = defs.ai.statecraft.strength_weight * advantage(with_us);
    sum.add(Cause::MilitaryStrength, strength);
    if !leaders
        .iter()
        .any(|leader| reach.are_neighbors(country, *leader))
    {
        let points = rules.far_away;
        sum.add(Cause::Concert(Concert::FarAway), -points);
    }
    sum.add(Cause::Concert(Concert::StayingOut), -rules.staying_out);
    sum.total()
}

/// How ready a member of a side is to give up what its leader signed away, instead of facing those
/// who demand it alone. From 0 on, it agrees.
pub(crate) fn explain_agreement(
    state: &State,
    defs: &Defs,
    reach: &Reach,
    war: WarId,
    country: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let conflict = &state.diplomacy.wars[war];
    let (Some(deal), Some(side)) = (&conflict.deal, conflict.side_of(country)) else {
        return 0.0;
    };
    let asked = deal.gains[1 - side].iter();
    let asked = asked.filter(|demand| payer(state, war, side, *demand) == country);
    let asked: Vec<Demand> = asked.collect();
    let Some(first) = asked.first() else {
        return 0.0;
    };
    let by = conflict.sides[1 - side].claimant(*first);
    let theater = first
        .node()
        .unwrap_or(defs.scenario.countries[country].capital);
    let sides = [vec![by], vec![country]];
    let relations = explain_relations(state, defs, by, country, None);
    let standoff = Standoff::at(state, defs, reach, sides, theater, relations);
    let demands = Demands::new(&asked).expect("I2: a deal has no more demands than fit");
    explain_submission_in(state, defs, &standoff, &demands, out)
}
