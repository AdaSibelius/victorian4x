//! The companies that carry freight: what they earn on their links, what they use up, and what
//! happens to a link that lacks it.

use defs::{Cause, CompanyId, Corporate, Defs, GoodId, IdVec, LinkId, NodeId, Posting, Term};

use super::super::freight::Takings;
use crate::explain::Sum;
use crate::state::{Accounts, Companies, Haulage, Source, State, Supply};

const KM_TONS: f64 = 1e6;

/// Whether companies run a link, and not local people.
pub(crate) fn is_carried(defs: &Defs, link: LinkId) -> bool {
    defs.companies
        .carried(defs.scenario.links[link].mode)
        .is_some()
}

/// Who runs each end of a link: the carrier of the country there, or at a frontier the one of the
/// other end.
pub(crate) fn runs(state: &State, defs: &Defs, link: LinkId) -> [Option<CompanyId>; 2] {
    if !is_carried(defs, link) {
        return [None; 2];
    }
    let def = &defs.scenario.links[link];
    let carrier = |node| state.governor(node).map(Companies::carrier);
    let [from, to] = [def.from, def.to].map(carrier);
    [from.or(to), to.or(from)]
}

/// What carriers at home at a node want to buy there.
pub(crate) fn supplies(
    state: &State,
    node: NodeId,
) -> impl Iterator<Item = (CompanyId, GoodId, f64)> + '_ {
    let companies = &state.companies;
    let supplies = companies.supplies.iter();
    let here = supplies.filter(move |((carrier, _), supply)| {
        supply.needed > 0.0 && companies.home[*carrier] == node
    });
    here.map(|((carrier, good), supply)| (*carrier, *good, supply.needed))
}

/// Pounds that the supplies of this week cost every company at today's prices.
pub(super) fn supply_costs(state: &State) -> IdVec<CompanyId, f64> {
    let mut costs: IdVec<CompanyId, f64> = state.companies.home.iter().map(|_| 0.0).collect();
    for ((carrier, good), supply) in &state.companies.supplies {
        let market = &state.nodes.market[state.companies.home[*carrier]];
        costs[*carrier] += supply.needed * market.price[*good];
    }
    costs
}

/// After the markets, the state of repair of the links of a carrier follows what it got of what it
/// needed.
pub(in crate::economy) fn repair(state: &mut State, defs: &Defs) {
    let speed = defs.companies.carriers.condition_speed;
    for supply in state.companies.supplies.values_mut() {
        let got = if supply.needed > 0.0 {
            (supply.used / supply.needed).min(1.0)
        } else {
            1.0
        };
        supply.got += speed * (got - supply.got);
    }
}

/// The more its links carried, the more a carrier uses up next week. Both ends share the needs of a
/// link.
fn plan_supplies(state: &mut State, defs: &Defs, takings: &IdVec<LinkId, Takings>) {
    for supply in state.companies.supplies.values_mut() {
        supply.needed = 0.0;
    }
    for link in takings.ids().filter(|link| takings[*link].tons > 0.0) {
        let def = &defs.scenario.links[link];
        let ends = runs(state, defs, link);
        let Some(rules) = defs.companies.carried(def.mode) else {
            continue;
        };
        let moved = takings[link].tons * def.distance_km / KM_TONS;
        for carrier in ends.into_iter().flatten() {
            for item in &rules.supplies {
                let new = Supply {
                    needed: 0.0,
                    used: 0.0,
                    got: 1.0,
                };
                let supplies = &mut state.companies.supplies;
                let supply = supplies.entry((carrier, item.good)).or_insert(new);
                supply.needed += item.amount * moved / 2.0;
            }
        }
    }
}

/// Divide what the links took in: crews get most of the normal fares, and carriers the rest and all
/// that full links charge on top, less the tax on their profit. Returns what the crews of each link
/// get.
pub(in crate::economy) fn collect_fares(
    state: &mut State,
    defs: &Defs,
    takings: &IdVec<LinkId, Takings>,
) -> IdVec<LinkId, f64> {
    let crew_share = defs.companies.carriers.crew_share;
    plan_supplies(state, defs, takings);
    let mut crews = IdVec::default();
    for link in takings.ids() {
        let taken = &takings[link];
        state.companies.haulage[link] = Haulage::default();
        let [Some(from), Some(to)] = runs(state, defs, link) else {
            crews.push(taken.fares + taken.surcharges);
            continue;
        };
        let fares = taken.fares * (1.0 - crew_share);
        state.companies.haulage[link] = Haulage {
            fares,
            surcharges: taken.surcharges,
        };
        for carrier in [from, to] {
            let companies = &mut state.companies;
            companies.post(carrier, |a: &mut Accounts| &mut a.fares, fares / 2.0);
            companies.post(
                carrier,
                |accounts| &mut accounts.surcharges,
                taken.surcharges / 2.0,
            );
        }
        crews.push(taken.fares - fares);
    }
    for country in defs.scenario.countries.ids() {
        let carrier = Companies::carrier(country);
        let Accounts {
            fares,
            surcharges,
            supplies,
            ..
        } = state.companies.accounts[carrier];
        let profit = (fares + surcharges + supplies).max(0.0);
        let tax = profit * state.countries.rates[country].profit_tax;
        if tax > 0.0 {
            let source = Source::Company(carrier);
            let posting = Posting::ProfitTax;
            state.countries.post(country, posting, source, tax);
            state
                .companies
                .post(carrier, |accounts| &mut accounts.profit_tax, -tax);
        }
    }
    crews
}

/// Share of the capacity of a link that its state of repair leaves. Links that local people run always
/// do.
pub(crate) fn explain_link_condition(
    state: &State,
    defs: &Defs,
    link: LinkId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut sum = Sum::new(out);
    sum.add(Cause::Whole, 1.0);
    let rules = defs.companies.carried(defs.scenario.links[link].mode);
    let carriers = || runs(state, defs, link).into_iter().flatten();
    if let Some(rules) = rules.filter(|_| carriers().next().is_some()) {
        let most = 1.0 - defs.companies.carriers.least_condition;
        let each = most / rules.supplies.len().max(1) as f64;
        for item in &rules.supplies {
            let supplies = &state.companies.supplies;
            let lacks = |carrier| {
                let supply = supplies.get(&(carrier, item.good));
                supply.map_or(0.0, |supply| 1.0 - supply.got)
            };
            let lacks = carriers().map(lacks).sum::<f64>() / 2.0;
            if lacks > 0.0 {
                sum.add(
                    Cause::Corporate(Corporate::LackOf(item.good)),
                    -each * lacks,
                );
            }
        }
    }
    sum.total()
}

/// Pounds that carriers earned on a link last week, before supplies and taxes.
pub(crate) fn explain_link_earnings(
    state: &State,
    link: LinkId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let haulage = &state.companies.haulage[link];
    let mut sum = Sum::new(out);
    sum.add(Cause::Corporate(Corporate::Fares), haulage.fares);
    sum.add(Cause::Corporate(Corporate::Surcharges), haulage.surcharges);
    sum.total()
}
