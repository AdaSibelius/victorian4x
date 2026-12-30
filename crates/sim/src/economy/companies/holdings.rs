//! Which part of its country's markets a company supplies, and what it holds back once that is most of
//! a market.

use std::collections::BTreeMap;

use defs::{BuildingId, Cause, CompanyId, Corporate, CountryId, Defs, GoodId, IdVec, NodeId, Term};

use crate::explain::Sum;
use crate::government::business_terms;
use crate::state::{Goods, State};

/// What companies offered at the last markets of their countries, looked up once.
pub(crate) struct Holdings {
    /// Units, by where.
    offered: BTreeMap<(CompanyId, GoodId), Vec<(NodeId, f64)>>,
    /// Units offered by anyone, imports included.
    supply: IdVec<CountryId, Goods>,
}

impl Holdings {
    pub(crate) fn new(state: &State, defs: &Defs) -> Self {
        let countries = state.countries.treasury.iter();
        let mut holdings = Self {
            offered: BTreeMap::new(),
            supply: countries.map(|_| crate::state::no_goods(defs)).collect(),
        };
        for node in state.nodes.owner.ids() {
            let Some(country) = state.nodes.owner[node] else {
                continue;
            };
            let market = &state.nodes.market[node];
            for good in market.supply.ids() {
                holdings.supply[country][good] += market.supply[good];
            }
            for ((good, building), units) in &market.offers {
                let Some(site) = state.companies.sites.get(building) else {
                    continue;
                };
                if state.country_of(site.company) != Some(country) {
                    continue;
                }
                let offered = holdings.offered.entry((site.company, *good)).or_default();
                match offered.last_mut() {
                    Some((last, sum)) if *last == node => *sum += units,
                    _ => offered.push((node, *units)),
                }
            }
        }
        holdings
    }

    /// The goods that a company offered.
    pub(crate) fn goods(&self, company: CompanyId) -> impl Iterator<Item = GoodId> + '_ {
        let all = (company, GoodId(0))..=(company, GoodId(u16::MAX));
        self.offered.range(all).map(|((_, good), _)| *good)
    }

    /// Share of all units of a good offered in its country that came from a company, by where it offered
    /// them.
    pub(crate) fn explain_share(
        &self,
        state: &State,
        company: CompanyId,
        good: GoodId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let mut sum = Sum::new(out);
        let offered = self.offered.get(&(company, good));
        if let Some((offered, country)) = offered.zip(state.country_of(company)) {
            for (node, units) in offered {
                sum.add(Cause::Node(*node), units / self.supply[country][good]);
            }
        }
        sum.total()
    }

    /// Share of its output that a company does without so that the rest sells for more, as far as the
    /// law lets it.
    pub(crate) fn explain_held_back(
        &self,
        state: &State,
        defs: &Defs,
        company: CompanyId,
        good: GoodId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let rules = &defs.companies.monopoly;
        let share = self.explain_share(state, company, good, None);
        let country = state.country_of(company);
        let allowed = country
            .is_some_and(|country| business_terms(defs, state.countries.laws[country]).holds_back);
        let mut sum = Sum::new(out);
        if !allowed || share <= rules.free_share {
            return sum.total();
        }
        let held = rules.held_per_share * (share - rules.free_share);
        sum.add(
            Cause::Corporate(Corporate::MarketShare),
            rules.held_per_share * share,
        );
        sum.add(
            Cause::Corporate(Corporate::FreeShare),
            -rules.held_per_share * rules.free_share,
        );
        if held > rules.most_held {
            sum.add(Cause::Limit, rules.most_held - held);
        }
        sum.total()
    }

    /// The same for a business: the good of which its company holds back the most decides. Places abroad
    /// hold nothing back.
    pub(crate) fn held_back(&self, state: &State, defs: &Defs, building: BuildingId) -> f64 {
        let Some(site) = state.companies.sites.get(&building) else {
            return 0.0;
        };
        let owner = state.nodes.owner[state.buildings.node[building]];
        if owner != state.country_of(site.company) {
            return 0.0;
        }
        let made = defs.methods[state.buildings.method[building]]
            .outputs
            .iter();
        let held = |good| self.explain_held_back(state, defs, site.company, good, None);
        made.map(|output| held(output.good)).fold(0.0, f64::max)
    }
}
