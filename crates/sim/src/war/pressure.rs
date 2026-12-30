//! Who would make demands of whom, and who would rather give in than fight.

use defs::{Cause, CountryId, Defs, Demand, Demands, Interrupt, NodeId, Term};

use super::plays::{can_grant, sides_between};
use super::reach::Reach;
use super::score::{explain_cost, share_of_people, subtract_costs};
use crate::diplomacy::explain_relations;
use crate::economy::{self, Roster};
use crate::explain::Sum;
use crate::state::State;

/// What one country has to think of before it makes demands of another, and the other one before it
/// gives in.
pub(crate) struct Standoff {
    /// Those who would fight for either of them.
    pub(crate) sides: [Vec<CountryId>; 2],
    /// Fighting power that each side can bring to where they would fight.
    power: [f64; 2],
    relations: f64,
}

impl Standoff {
    /// `relations` are those between the two.
    pub(crate) fn new(
        state: &State,
        defs: &Defs,
        reach: &Reach,
        countries: [CountryId; 2],
        relations: f64,
    ) -> Self {
        let sides = sides_between(state, countries);
        let theater = reach.theater(state, defs, countries);
        Self::at(defs, reach, sides, theater, relations)
    }

    pub(super) fn at(
        defs: &Defs,
        reach: &Reach,
        sides: [Vec<CountryId>; 2],
        theater: NodeId,
        relations: f64,
    ) -> Self {
        let power = [&sides[0], &sides[1]].map(|members| {
            let members = members.iter();
            let each = members.map(|member| reach.explain_power(defs, *member, theater, None));
            each.sum::<f64>()
        });
        Self {
            sides,
            power,
            relations,
        }
    }

    /// From -1, when only the allies of the second country have fleets and armies, to 1, when only
    /// those of the first do. Even sides, and two without any, are at 0.
    fn advantage(&self) -> f64 {
        let [ours, theirs] = self.power;
        if ours + theirs > 0.0 {
            (ours - theirs) / (ours + theirs)
        } else {
            0.0
        }
    }
}

fn standoff(state: &State, defs: &Defs, countries: [CountryId; 2]) -> Standoff {
    let relations = explain_relations(state, defs, countries[0], countries[1], None);
    let reach = Reach::between(state, defs, countries);
    Standoff::new(state, defs, &reach, countries, relations)
}

/// How much `country` wants to make demands of `target`. From 0 on, it does.
pub(crate) fn explain_threat(
    state: &State,
    defs: &Defs,
    country: CountryId,
    target: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let standoff = standoff(state, defs, [country, target]);
    explain_threat_in(state, defs, country, &standoff, out)
}

/// The same, once it is known how the two stand to each other.
pub(crate) fn explain_threat_in(
    state: &State,
    defs: &Defs,
    country: CountryId,
    standoff: &Standoff,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let rules = &defs.ai.statecraft;
    let mut sum = Sum::new(out);
    let advantage = standoff.advantage();
    sum.add(Cause::MilitaryStrength, rules.strength_weight * advantage);
    sum.add(
        Cause::Relations,
        -rules.relations_weight * standoff.relations,
    );
    sum.add(Cause::RiskOfWar, -rules.risk_of_war);
    let years = years_of_peace(state, defs, country).min(rules.peace_years);
    sum.add(Cause::YearsOfPeace, rules.peace_weight * years);
    sum.total()
}

/// Since the last play or war of a country was settled, or else since the campaign began. The event
/// log is where the state remembers that.
fn years_of_peace(state: &State, defs: &Defs, country: CountryId) -> f64 {
    let settled = state.log.iter().rev().find(|entry| {
        matches!(entry.interrupt, Interrupt::PeaceSigned(war)
            if state.diplomacy.wars[war].side_of(country).is_some())
    });
    let since = settled.map_or(defs.scenario.start, |entry| entry.date);
    f64::from(state.date.months() - since.months()) / 12.0
}

/// How ready the second country is to grant `demands` to the first without a war. From 0 on, it
/// gives in.
pub(crate) fn explain_submission(
    state: &State,
    defs: &Defs,
    countries: [CountryId; 2],
    demands: &Demands,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    explain_submission_in(state, defs, &standoff(state, defs, countries), demands, out)
}

/// The same, once it is known how the two stand to each other.
pub(crate) fn explain_submission_in(
    state: &State,
    defs: &Defs,
    standoff: &Standoff,
    demands: &Demands,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let rules = &defs.ai.statecraft;
    let mut sum = Sum::new(out);
    let advantage = standoff.advantage();
    sum.add(Cause::MilitaryStrength, rules.strength_weight * advantage);
    sum.add(Cause::Pride, -rules.pride);
    subtract_costs(&mut sum, state, defs, &standoff.sides[1], demands);
    sum.total()
}

pub(crate) fn explain_demand_cost(
    state: &State,
    defs: &Defs,
    countries: [CountryId; 2],
    demand: Demand,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let [_, members] = sides_between(state, countries);
    let share = |node| share_of_people(state, node, &members);
    explain_cost(defs, demand, share, out)
}

/// Everything that the first country could demand of the second now, one by one. In a war that
/// includes the nodes of its allies.
pub(crate) fn demandable(state: &State, defs: &Defs, countries: [CountryId; 2]) -> Vec<Demand> {
    let from = payers(state, countries);
    let ports = economy::ports(defs, state, &Roster::new(state));
    let nodes = state.nodes.owner.ids();
    demands_on(state, defs, &from, nodes, |node| ports[node])
}

/// Whom the first country can make demands of: the second, and its allies in a war between them.
pub(crate) fn payers(state: &State, countries: [CountryId; 2]) -> Vec<CountryId> {
    let [country, target] = countries;
    match state.diplomacy.war_between(country, target) {
        Some(_) => {
            let [_, members] = sides_between(state, countries);
            members
        }
        None => vec![target],
    }
}

/// Everything that can be demanded of the countries `from`, whose nodes are among `nodes`.
pub(crate) fn demands_on(
    state: &State,
    defs: &Defs,
    from: &[CountryId],
    nodes: impl Iterator<Item = NodeId>,
    is_port: impl Fn(NodeId) -> bool,
) -> Vec<Demand> {
    nodes
        .flat_map(|node| [Demand::Cession(node), Demand::TreatyPort(node)])
        .chain([Demand::Reparations])
        .filter(|demand| can_grant(state, defs, from, *demand, &is_port).is_ok())
        .collect()
}
