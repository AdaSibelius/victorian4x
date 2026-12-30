//! Price levels, and the banks that hold them steady by creating money (ADR-063). A bank lends new
//! notes to owners and calls them in again; everything else is coin, of which there is always the
//! same amount.

use defs::{Cause, Corporate, CountryId, Defs, NodeId, Posting, Term};

use super::capital::{self, collect, hand_out, savings};
use crate::explain::Sum;
use crate::state::{Source, State};

const MONTHS_PER_YEAR: f64 = 12.0;

/// Once a month, normal prices follow those that people pay. Without this, no shortage and no
/// amount of money could move a price for long (ADR-006 ties it to its base).
pub(super) fn follow_prices(state: &mut State, defs: &Defs) {
    let rules = &defs.budget.bank;
    for country in defs.scenario.countries.ids() {
        let paid = explain_prices_paid(state, defs, country, None);
        let goal = state.countries.rates[country].price_goal;
        let bank = &mut state.countries.bank[country];
        // Nothing was sold.
        if paid > 0.0 {
            bank.prices_paid += (paid - bank.prices_paid) / rules.average_months;
        }
        let gap = bank.prices_paid / (bank.level * rules.normal_prices) - 1.0;
        bank.level *= 1.0 + rules.price_level_speed * gap;
        bank.prices_wanted *= (1.0 + goal).powf(1.0 / MONTHS_PER_YEAR);
    }
    let banks = &state.countries.bank;
    let mean = banks.iter().map(|bank| bank.level).sum::<f64>() / banks.len().max(1) as f64;
    let levels = state.nodes.owner.iter();
    let levels = levels.map(|owner| owner.map_or(mean, |country| banks[country].level));
    state.nodes.level = levels.collect();
}

/// Once a month, each bank lends more notes while prices are below what it wants, and calls some in
/// while they are above it. Owners pay interest on them, and the state gets that.
pub(super) fn issue_notes(state: &mut State, defs: &Defs) {
    let rules = &defs.budget.bank;
    let months = state.date.months() - defs.scenario.start.months();
    let owners = capital::owners(state, defs);
    for country in defs.scenario.countries.ids() {
        let bank = &mut state.countries.bank[country];
        bank.notes_before = bank.notes();
        bank.notes_issued = 0.0;
        let owners = &owners[country];
        if i64::from(months) < i64::from(rules.opens_after_months)
            || capital::people(state, owners) <= 0.0
        {
            continue;
        }
        let money = explain_money(state, country, None);
        let bank = &state.countries.bank[country];
        let notes = bank.notes_before;
        let gap = bank.prices_wanted / bank.prices_paid - 1.0;
        let most = rules.most_change * money;
        let wanted = (rules.speed * gap * money).clamp(-most, most);
        // Above the limit, it calls notes in whatever prices do.
        let allowed = (rules.most_notes * money - notes).max(-most);
        let at_least = -notes.min(rules.repay_share * savings(state, owners));
        let change = wanted.min(allowed).max(at_least);
        if change > 0.0 {
            hand_out(state, owners, change, |savings| &mut savings.bank);
        } else {
            collect(state, owners, -change, |savings| &mut savings.bank);
        }
        state.countries.bank[country].notes_issued = change;

        let due = (notes + change) * rules.interest / MONTHS_PER_YEAR;
        let due = due.min(rules.repay_share * savings(state, owners));
        collect(state, owners, due, |savings| &mut savings.bank);
        state
            .countries
            .post(country, Posting::BankProfit, Source::Bank, due);
    }
}

/// What everyone paid at the last markets of a country, as a share of what the same goods cost at
/// base prices, by good. 0 if nothing was sold.
pub(crate) fn explain_prices_paid(
    state: &State,
    defs: &Defs,
    country: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let nodes = state.nodes.owner.ids();
    let ours: Vec<NodeId> = nodes
        .filter(|node| state.nodes.owner[*node] == Some(country))
        .collect();
    let markets = || ours.iter().map(|node| &state.nodes.market[*node]);
    let goods = defs.goods.ids();
    let sold = goods.map(|good| (good, markets().map(|market| market.sold[good]).sum::<f64>()));
    let sold: Vec<_> = sold.filter(|(_, units)| *units > 0.0).collect();
    let at_base = sold
        .iter()
        .map(|(good, units)| units * defs.goods[*good].base_price);
    let at_base: f64 = at_base.sum();
    let mut sum = Sum::new(out);
    for (good, _) in sold {
        let paid = markets().map(|market| market.sold[good] * market.price[good]);
        sum.add(Cause::Good(good), paid.sum::<f64>() / at_base);
    }
    sum.total()
}

/// Pounds in the hands of everyone and everything in a country.
pub(crate) fn explain_money(state: &State, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
    let ours = |node: NodeId| state.nodes.owner[node] == Some(country);
    let pops = state.pops.node.ids();
    let pops = pops.filter(|pop| ours(state.pops.node[*pop]));
    let buildings = state.buildings.node.ids();
    let buildings = buildings.filter(|building| ours(state.buildings.node[*building]));
    let sites = state.nodes.projects.ids().filter(|node| ours(*node));
    let projects = sites.flat_map(|node| &state.nodes.projects[node]);
    let mut sum = Sum::new(out);
    sum.add(Cause::Treasury, state.countries.treasury[country]);
    sum.add(Cause::Savings, pops.map(|pop| state.pops.wealth[pop]).sum());
    let cash = buildings.map(|building| state.buildings.cash[building]);
    sum.add(Cause::Businesses, cash.sum());
    let funds = projects.filter_map(|project| project.purse);
    sum.add(Cause::BuildingFunds, funds.sum());
    let companies = state.companies.cash.ids();
    let companies = companies.filter(|company| state.country_of(*company) == Some(country));
    let cash = companies.map(|company| state.companies.cash[company]);
    sum.add(Cause::Corporate(Corporate::Companies), cash.sum());
    sum.total()
}

/// Pounds of notes that the bank of a country has lent.
pub(crate) fn explain_notes(state: &State, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
    let bank = &state.countries.bank[country];
    let mut sum = Sum::new(out);
    sum.add(Cause::NotesBefore, bank.notes_before);
    sum.add(Cause::NotesIssued, bank.notes_issued);
    sum.total()
}

/// The same as a share of all money in the country.
pub(crate) fn explain_notes_share(
    state: &State,
    country: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let money = explain_money(state, country, None);
    let bank = &state.countries.bank[country];
    let mut sum = Sum::new(out);
    if money > 0.0 {
        sum.add(Cause::NotesBefore, bank.notes_before / money);
        sum.add(Cause::NotesIssued, bank.notes_issued / money);
    }
    sum.total()
}
