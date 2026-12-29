//! What states take besides a share of income: the excises and the land tax. Port dues are part of
//! what freight costs (see `freight::links`).

use defs::{CountryId, Defs, NodeId, PopId, Posting};

use super::capital::savings;
use super::land::{self, Landlords};
use super::orders::{Order, Payer, Purpose};
use super::roster::Roster;
use super::settlement::spend;
use crate::state::{Source, State};

/// The share of the price that a buyer pays the state on top of it.
pub(super) fn excise(state: &State, order: &Order) -> f64 {
    let Payer::Pop(pop) = order.payer else {
        return 0.0;
    };
    let Some(country) = state.governor(state.pops.node[pop]) else {
        return 0.0;
    };
    let rates = &state.countries.rates[country];
    match order.purpose {
        Purpose::LuxuryNeed { .. } => rates.comforts,
        _ => rates.necessities,
    }
}

/// The excise on an order for which its payer just paid `pounds`. The order was cut to what they
/// can afford with it.
pub(super) fn pay_excise(state: &mut State, order: &Order, pounds: f64) {
    let tax = pounds * excise(state, order);
    let Payer::Pop(pop) = order.payer else {
        return;
    };
    let Some(country) = state.governor(state.pops.node[pop]) else {
        return;
    };
    if tax <= 0.0 {
        return;
    }
    spend(&mut state.pops.wealth[pop], tax);
    state.pops.savings[pop].excise -= tax;
    let posting = match order.purpose {
        Purpose::LuxuryNeed { .. } => Posting::ComfortExcise,
        _ => Posting::NecessityExcise,
    };
    let source = Source::Pop(pop);
    state.countries.post(country, posting, source, tax);
}

/// A share of what every plot at a node yields. Landlords pay it on their part, the rent, and those
/// who live on the plot on the rest.
pub(super) fn tax_land(
    state: &mut State,
    defs: &Defs,
    roster: &Roster,
    landlords: &Landlords,
    node: NodeId,
) {
    let Some(country) = state.governor(node) else {
        return;
    };
    let rate = state.countries.rates[country].land_tax;
    if rate <= 0.0 {
        return;
    }
    let landlords = landlords.of(state, node);
    let rent = if landlords.is_empty() {
        0.0
    } else {
        land::terms(state, defs, node).0
    };
    let mut on_rents = 0.0;
    for pop in roster.pops[node].iter().copied() {
        let tax = rate * land::yields(state, defs, pop);
        on_rents += tax * rent;
        levy(state, country, &[pop], tax * (1.0 - rent));
    }
    levy(state, country, &landlords, on_rents);
}

/// Take a land tax from people by what each of them has, and no more than that.
fn levy(state: &mut State, country: CountryId, pops: &[PopId], pounds: f64) {
    let all = savings(state, pops);
    let paid = pounds.min(all);
    if paid <= 0.0 {
        return;
    }
    for pop in pops {
        let part = state.pops.wealth[*pop] * paid / all;
        spend(&mut state.pops.wealth[*pop], part);
        state.pops.savings[*pop].land_tax -= part;
        let source = Source::Pop(*pop);
        state
            .countries
            .post(country, Posting::LandTax, source, part);
    }
}
