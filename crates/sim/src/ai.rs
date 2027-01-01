//! The countries that nobody plays. Once a month, once a week in a crisis, and for reforms once a
//! year, each of them looks at the world and gives commands that have to pass the same checks as a
//! player's. So do the companies and owners in every country, who build with their own money. A
//! treasury may set the rates of its country even if somebody plays it. What they think of the world
//! follows from it alone. When they get to treaties and demands is drawn from the generator in the
//! state, so a replay of the player's commands brings back theirs.

mod armament;
mod budget;
mod campaigns;
mod colonies;
mod companies;
mod crises;
mod demands;
mod favors;
mod industry;
mod owners;
mod peace;
mod reforms;
mod statecraft;

use defs::{CountryId, Defs, Interrupt, WorldCommand};

use crate::command;
use crate::diplomacy::Nations;
use crate::state::State;
use crate::war::Reach;

/// One country after the other, each with what the ones before it did in mind.
pub(crate) fn monthly(state: &mut State, defs: &Defs) {
    let roster = crate::economy::Roster::new(state);
    let countries: Vec<CountryId> = defs.scenario.countries.ids().collect();
    for country in &countries {
        let mut plans = industry::new_levels(state, defs, &roster, *country);
        companies::grow(state, defs, &roster, *country, &mut plans);
        owners::invest(state, defs, *country, plans);
        budget::set_rates(state, defs, *country);
    }
    let reach = Reach::new(state, defs);
    let nations = Nations::new(state, defs);
    for country in countries.into_iter().filter(|id| !is_played(defs, *id)) {
        favors::set_subsidy(state, defs, country);
        favors::sell_charter(state, defs, country);
        industry::invest(state, defs, &roster, country);
        colonies::claim(state, defs, country);
        armament::arm(state, defs, &nations, country);
        statecraft::negotiate(state, defs, &reach, &nations, country);
        campaigns::deploy(state, defs, country);
    }
}

/// What cannot wait for the next month: conflicts that may come to war, and wars that may end.
pub(crate) fn weekly(state: &mut State, defs: &Defs) {
    crises::react(state, defs);
    for country in defs.scenario.countries.ids() {
        if !is_played(defs, country) {
            peace::seek_peace(state, defs, country);
        }
    }
}

/// Every New Year, after the interest groups were asked.
pub(crate) fn yearly(state: &mut State, defs: &Defs) {
    for country in defs.scenario.countries.ids() {
        if !is_played(defs, country) {
            reforms::reform(state, defs, country);
        }
    }
}

fn is_played(defs: &Defs, country: CountryId) -> bool {
    !defs.ai.enabled || defs.scenario.player == Some(country)
}

/// Do what a player could do, if the rules allow it.
fn order(state: &mut State, defs: &Defs, command: WorldCommand) -> bool {
    let allowed = command::check(state, defs, command).is_ok();
    if allowed {
        command::apply(state, defs, command);
    }
    allowed
}

/// Pounds that a country can spend today without touching its reserve.
fn budget(state: &State, defs: &Defs, country: CountryId) -> f64 {
    let weekly = state.countries.averages[country].regular_spending;
    state.countries.treasury[country] - defs.ai.industry.reserve_weeks * weekly
}

/// Whether a player has to know about an event. What they did themselves is no news to them.
pub(crate) fn is_news(state: &State, defs: &Defs, interrupt: Interrupt) -> bool {
    let played = |country: &CountryId| is_played(defs, *country);
    let diplomacy = &state.diplomacy;
    match interrupt {
        Interrupt::NewYear => true,
        Interrupt::PactProposed(treaty) => played(&diplomacy.treaties[treaty].countries[1]),
        Interrupt::PactSigned(treaty)
        | Interrupt::PactRefused(treaty)
        | Interrupt::TreatyEnded(treaty) => diplomacy.treaties[treaty].countries.iter().any(played),
        Interrupt::DemandsMade(war) => {
            let [first, second] = &diplomacy.wars[war].sides;
            !played(&first.leader()) && first.members.iter().chain(&second.members).any(played)
        }
        Interrupt::PeaceOffered { war, by } | Interrupt::DealOffered { war, by } => {
            let mut sides = diplomacy.wars[war].sides.iter();
            sides.any(|side| side.leader() != by && played(&side.leader()))
        }
        Interrupt::WarDeclared(war) | Interrupt::PeaceSigned(war) | Interrupt::DealSigned(war) => {
            let sides = &diplomacy.wars[war].sides;
            sides.iter().flat_map(|side| &side.members).any(played)
        }
        Interrupt::CalledToArms { ally, .. } => played(&ally),
        Interrupt::CallRefused { war, by }
        | Interrupt::SideJoined { war, by }
        | Interrupt::DemandAdded { war, by }
        | Interrupt::ConferenceCalled { war, by }
        | Interrupt::DealRefused { war, by } => {
            let sides = &diplomacy.wars[war].sides;
            !played(&by) && sides.iter().flat_map(|side| &side.members).any(played)
        }
        Interrupt::NodeTaken { node, by } => {
            played(&by) || state.nodes.owner[node].iter().any(played)
        }
        Interrupt::FrontierClaimed { by, .. } => !played(&by),
        Interrupt::ColonyEstablished { .. } => true,
        Interrupt::Bankrupt(country) => {
            let lenders = state.countries.debt[country].loans.keys();
            lenders.chain([&country]).any(played)
        }
    }
}
