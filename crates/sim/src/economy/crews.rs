//! People who move goods and build: hired each week from those whom no building hired, by the links
//! and building sites of their place (ADR-058).

use defs::{Defs, IdVec, LinkId, NodeId, PopId, Posting, ProfessionId};

use super::construction;
use super::finance::{pay_by_size, receive, Income};
use super::livings::{appoint, idle};
use super::roster::Roster;
use super::settlement::spend;
use crate::state::{Source, State};

/// Crews at both ends of a link share what it `earned`: their usual wage, and what is left beyond.
/// When nobody there is looking for work, all free people at its ends move the goods and share the
/// money.
pub(super) fn move_goods(
    state: &mut State,
    defs: &Defs,
    roster: &Roster,
    earned: &IdVec<LinkId, f64>,
) {
    for link in earned.ids().filter(|link| earned[*link] > 0.0) {
        let def = &defs.scenario.links[link];
        let ends = [def.from, def.to];
        let crew = carriers(state, defs, roster, ends, earned[link]);
        let wages: f64 = crew.iter().map(|(_, _, pounds)| pounds).sum();
        for (pop, workers, pounds) in &crew {
            state.pops.livings[*pop].transport += workers;
            let part = earned[link] * pounds / wages;
            receive(state, state.pops.node[*pop], *pop, part, Income::Freight);
        }
        if crew.is_empty() {
            share(state, roster, ends, earned[link]);
        }
    }
}

/// As many as the money pays for, of one profession after the other, with their wages.
fn carriers(
    state: &State,
    defs: &Defs,
    roster: &Roster,
    ends: [NodeId; 2],
    pounds: f64,
) -> Vec<(PopId, f64, f64)> {
    let mut left = pounds;
    let mut crew = Vec::new();
    for profession in &defs.livelihoods.transport.professions {
        let there = ends
            .iter()
            .filter_map(|node| roster.pop_of.get(&(*node, *profession)));
        let free: Vec<_> = there.map(|pop| (*pop, idle(state, defs, *pop))).collect();
        let wage = |pop: PopId| state.pops.wage[pop];
        let wages: f64 = free.iter().map(|(pop, idle)| idle * wage(*pop)).sum();
        if left <= 0.0 || wages <= 0.0 {
            continue;
        }
        let part = (left / wages).min(1.0);
        left -= wages * part;
        let hired = free.into_iter().filter(|(_, idle)| *idle > 0.0);
        crew.extend(hired.map(|(pop, idle)| (pop, idle * part, idle * part * wage(pop))));
    }
    crew
}

fn share(state: &mut State, roster: &Roster, ends: [NodeId; 2], pounds: f64) {
    let people = |state: &State, node: NodeId| -> Vec<PopId> {
        let pops = roster.pops[node].iter().copied();
        pops.filter(|pop| !state.pops.enslaved[*pop]).collect()
    };
    let groups = ends.map(|node| (node, people(state, node)));
    let size = |pops: &[PopId]| pops.iter().map(|pop| state.pops.size[*pop]).sum::<f64>();
    let sizes = [size(&groups[0].1), size(&groups[1].1)];
    let all = sizes[0] + sizes[1];
    for ((node, pops), size) in groups.into_iter().zip(sizes) {
        if size > 0.0 {
            pay_by_size(state, node, &pops, pounds * size / all, Income::Freight);
        }
    }
}

/// Every site that has goods to work with hires a crew for the coming week. Owners pay for their
/// projects and states for theirs, in advance and never on credit.
pub(super) fn build(state: &mut State, defs: &Defs, roster: &Roster) {
    let rules = &defs.livelihoods.building;
    let crew = f64::from(rules.crew);
    for node in state.nodes.projects.ids() {
        let first = state.nodes.projects[node].first();
        let Some((project, country)) = first.zip(state.governor(node)) else {
            continue;
        };
        let days = construction::days_to_hire_for(defs, project);
        if crew <= 0.0 || days <= 0.0 {
            continue;
        }
        let purse = project.purse;
        let funds = purse.unwrap_or(state.countries.treasury[country]).max(0.0);
        let weeks = days / construction::WEEK;
        let hired = appoint(state, defs, roster, node, &rules.professions, crew * weeks);
        let wages: f64 = hired
            .iter()
            .map(|(pop, workers)| workers * state.pops.wage[*pop])
            .sum();
        let kept = if wages > funds { funds / wages } else { 1.0 };
        let mut at_work = 0.0;
        for (pop, workers) in hired {
            at_work += workers * kept;
            state.pops.livings[pop].building += workers * kept;
            let pounds = workers * kept * state.pops.wage[pop];
            receive(state, node, pop, pounds, Income::Building);
        }
        let project = &mut state.nodes.projects[node][0];
        project.days_paid += at_work / crew * construction::WEEK;
        match &mut project.purse {
            Some(purse) => spend(purse, wages * kept),
            None => {
                let source = Source::Node(node);
                let countries = &mut state.countries;
                countries.post(country, Posting::BuilderPay, source, -wages * kept);
            }
        }
    }
}

/// Pounds for a crew at a node over so many days of work, by the wage of those asked first there.
pub(super) fn wages(defs: &Defs, wage_of: impl Fn(ProfessionId) -> Option<f64>, days: f64) -> f64 {
    let rules = &defs.livelihoods.building;
    let mut professions = rules.professions.iter();
    let wage = professions.find_map(|profession| wage_of(*profession));
    f64::from(rules.crew) * wage.unwrap_or(0.0) * days / construction::WEEK
}
