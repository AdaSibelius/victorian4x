//! Who has a say in a country, what they think of its government, and how much unrest that makes.

use defs::{Cause, Concert, CountryId, Defs, IdVec, IgId, Livelihood, PopId, Term};

use super::laws::explain_average_tariff;
use crate::diplomacy::explain_tariff_rate;
use crate::economy::{
    explain_real_wage, explain_standard_of_living, explain_support, in_bondage, scarcity,
};
use crate::explain::Sum;
use crate::state::{Mood, Role, Standing, State};
use crate::war;

/// The monthly count: every group's clout and approval under present conditions.
pub(crate) fn count(state: &mut State, defs: &Defs) {
    let standing = state.countries.laws.ids().map(|country| {
        let mut standing = clout(state, defs, country);
        for group in standing.ids() {
            standing[group].mood = mood(state, defs, country, group);
        }
        standing
    });
    state.countries.standing = standing.collect();
}

/// Whoever comes or goes with a piece of land has a say from that day on or no longer. What the
/// groups think is left to the monthly count.
pub(crate) fn recount_clout(state: &mut State, defs: &Defs) {
    for country in state.countries.laws.ids() {
        let mut recounted = clout(state, defs, country);
        let before = &mut state.countries.standing[country];
        for group in recounted.ids() {
            recounted[group].mood = std::mem::take(&mut before[group].mood);
        }
        *before = recounted;
    }
}

/// People who lean to a group, by pop.
fn followers(
    state: &State,
    defs: &Defs,
    citizens: impl Iterator<Item = PopId>,
    group: IgId,
) -> Vec<(PopId, f64)> {
    citizens
        .map(|pop| {
            let share = explain_support(state, defs, pop, group, None);
            (pop, state.pops.size[pop] * share)
        })
        .filter(|(_, people)| *people > 0.0)
        .collect()
}

/// Every follower counts, those with savings more than others. Laws then favor some groups. All
/// groups of a country with people in it share 100%.
fn clout(state: &State, defs: &Defs, country: CountryId) -> IdVec<IgId, Standing> {
    let unit = defs.governance.politics.wealth_unit;
    let mut standing: IdVec<IgId, Standing> = defs
        .interest_groups
        .ids()
        .map(|group| {
            let strength = followers(state, defs, state.citizens(country), group)
                .into_iter()
                .map(|(pop, people)| {
                    let savings = state.pops.wealth[pop] / state.pops.size[pop];
                    (pop, people * (1.0 + savings / unit).sqrt())
                });
            Standing {
                backing: strength.collect(),
                ..Standing::default()
            }
        })
        .collect();
    for law in state.countries.laws[country].each() {
        for stance in &defs.governance.laws[law].stances {
            if stance.clout != 1.0 {
                standing[stance.group].favor.insert(law, stance.clout);
            }
        }
    }
    let all: f64 = standing.iter().map(|group| group_clout(group, None)).sum();
    if all > 0.0 {
        for strength in standing.iter_mut().flat_map(|g| g.backing.values_mut()) {
            *strength /= all;
        }
    }
    standing
}

fn group_clout(standing: &Standing, out: Option<&mut Vec<Term>>) -> f64 {
    let mut sum = Sum::new(out);
    for (pop, share) in &standing.backing {
        sum.add(Cause::Pop(*pop), *share);
    }
    for (law, factor) in &standing.favor {
        sum.scale(Cause::Law(*law), *factor);
    }
    sum.total()
}

/// What followers live like and earn moves a group as much as the government's decisions.
fn mood(state: &State, defs: &Defs, country: CountryId, group: IgId) -> Mood {
    let rules = &defs.governance.politics;
    let mut mood = Mood {
        income_tax: -rules.tax_weight * state.countries.rates[country].income_tax,
        ..Mood::default()
    };
    let citizens = || state.citizens(country);
    if !followers(state, defs, citizens(), group).is_empty() {
        let living = explain_group_living(state, defs, citizens(), group, None);
        mood.living = rules.living_weight * (living - rules.expected_living);
        let wage = explain_group_real_wage(state, defs, citizens(), group, None);
        // From -1 for wages that buy nothing toward 1, with 0 where they buy all needs once.
        mood.real_wage = rules.wage_weight * scarcity(wage, 1.0);
    }
    for law in state.countries.laws[country].each() {
        let stances = defs.governance.laws[law].stances.iter();
        for stance in stances.filter(|stance| stance.group == group) {
            mood.laws.insert(law, stance.approval);
        }
    }
    if state.days_elapsed < state.countries.debt[country].shut_until {
        let creditors = rules.creditors.iter();
        let ours = creditors.filter(|creditor| creditor.group == group);
        mood.bankruptcy = ours.map(|creditor| creditor.approval).sum();
    }
    let interests = rules.tariff_interests.iter();
    for interest in interests.filter(|interest| interest.group == group) {
        let of =
            |partner| explain_tariff_rate(state, defs, [country, partner], interest.good, None);
        let rate = explain_average_tariff(state, country, interest.good, of, None);
        mood.tariffs.insert(interest.good, interest.approval * rate);
    }
    mood
}

/// A group's share of all clout in a country, from 0 to 1, by pop.
pub(crate) fn explain_clout(
    state: &State,
    country: CountryId,
    group: IgId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    group_clout(&state.countries.standing[country][group], out)
}

/// Points of approval, below 0 for discontent.
pub(crate) fn explain_approval(
    state: &State,
    country: CountryId,
    group: IgId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mood = &state.countries.standing[country][group].mood;
    let mut sum = Sum::new(out);
    sum.add(Cause::LivingStandard, mood.living);
    sum.add(Cause::RealWage, mood.real_wage);
    sum.add(Cause::IncomeTax, mood.income_tax);
    if mood.bankruptcy != 0.0 {
        sum.add(Cause::Bankruptcy, mood.bankruptcy);
    }
    for (law, points) in &mood.laws {
        sum.add(Cause::Law(*law), *points);
    }
    for (good, points) in &mood.tariffs {
        sum.add(Cause::TariffsOn(*good), *points);
    }
    sum.total()
}

/// Share of a country's clout that is turned against its government, by group, and what its serfs and
/// enslaved people add, who have no clout. From 0 to 1.
pub(crate) fn explain_unrest(
    state: &State,
    defs: &Defs,
    country: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut sum = Sum::new(out);
    for group in defs.interest_groups.ids() {
        let approval = explain_approval(state, country, group, None);
        let anger = (-approval / defs.governance.politics.unrest_at).clamp(0.0, 1.0);
        let clout = explain_clout(state, country, group, None);
        sum.add(Cause::LeaningTo(group), clout * anger);
    }
    let laws = state.countries.laws[country].each();
    if laws
        .iter()
        .any(|law| defs.governance.laws[*law].effect.is_bondage())
    {
        let people: f64 = state
            .citizens(country)
            .map(|pop| state.pops.size[pop])
            .sum();
        for (living, enslaved) in [(Livelihood::Serfdom, false), (Livelihood::Slavery, true)] {
            let bound = state.citizens(country);
            let bound = bound.filter(|pop| state.pops.enslaved[*pop] == enslaved);
            let bound: f64 = bound.map(|pop| in_bondage(state, defs, pop)).sum();
            if bound > 0.0 {
                let share = bound / people;
                sum.add(
                    Cause::Living(living),
                    defs.governance.politics.bondage_unrest * share,
                );
            }
        }
    }
    if let Some(Role { war, side }) = state.diplomacy.role_of(country) {
        let tired = war::explain_exhaustion(state, defs, war, side, None);
        if tired > 0.0 {
            let unrest = defs.diplomacy.pressure.unrest_per_point * tired;
            sum.add(Cause::Concert(Concert::Exhaustion), unrest);
        }
    }
    if sum.total() > 1.0 {
        sum.add(Cause::Limit, 1.0 - sum.total());
    }
    sum.total()
}

/// The standard of living of a group's average follower among these citizens, by pop.
pub(crate) fn explain_group_living(
    state: &State,
    defs: &Defs,
    citizens: impl Iterator<Item = PopId>,
    group: IgId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    average(&followers(state, defs, citizens, group), out, |pop| {
        explain_standard_of_living(defs, &state.pops, pop, None)
    })
}

/// What the wage of a group's average follower among these citizens buys, by pop.
pub(crate) fn explain_group_real_wage(
    state: &State,
    defs: &Defs,
    citizens: impl Iterator<Item = PopId>,
    group: IgId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    average(&followers(state, defs, citizens, group), out, |pop| {
        explain_real_wage(state, defs, pop, None)
    })
}

fn average(
    followers: &[(PopId, f64)],
    out: Option<&mut Vec<Term>>,
    value: impl Fn(PopId) -> f64,
) -> f64 {
    let all: f64 = followers.iter().map(|(_, people)| people).sum();
    let mut sum = Sum::new(out);
    for (pop, people) in followers {
        sum.add(Cause::Pop(*pop), people / all * value(*pop));
    }
    sum.total()
}
