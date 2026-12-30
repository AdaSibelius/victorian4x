//! What countries charge on each other's goods, after what their treaties take off.

use std::collections::BTreeMap;

use defs::{Cause, Concert, CountryId, Defs, GoodId, Pact, Term, TreatyId, TreatyTerms};

use super::blocs::Blocs;
use crate::explain::Sum;
use crate::state::{Goods, State};

/// What decides the tariffs of one country on the goods of another.
#[derive(Clone, Copy)]
pub(crate) struct Customs {
    importer: CountryId,
    partner: CountryId,
    /// The importer, or the leader of its customs union.
    set_by: CountryId,
    trade: Option<TreatyId>,
    /// The partner protects the importer.
    protection: Option<TreatyId>,
    union: Option<TreatyId>,
}

impl Customs {
    pub(super) fn between(state: &State, countries: [CountryId; 2]) -> Self {
        let trade = |a, b| state.diplomacy.pact(a, b, Pact::Trade);
        Self::of(&Blocs::new(state), trade, countries)
    }

    fn of(
        blocs: &Blocs,
        trade: impl Fn(CountryId, CountryId) -> Option<TreatyId>,
        [importer, partner]: [CountryId; 2],
    ) -> Self {
        let union = blocs.union(importer, partner);
        let set_by = match union {
            Some(_) => importer,
            None => blocs.customs(importer),
        };
        let own = trade(importer, partner);
        let patron = blocs.patron(importer).filter(|(id, _)| *id == partner);
        Self {
            importer,
            partner,
            set_by,
            // A pact that a member signed before it joined still holds.
            trade: own.or_else(|| trade(set_by, partner).filter(|_| set_by != importer)),
            protection: patron.map(|(_, treaty)| treaty),
            union,
        }
    }

    pub(super) fn is_union(&self) -> bool {
        self.union.is_some()
    }

    /// Share of the price at the origin.
    pub(crate) fn explain_rate(
        &self,
        state: &State,
        defs: &Defs,
        good: GoodId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let mut sum = Sum::new(out);
        let cause = match self.set_by == self.importer {
            true => Cause::AsSet,
            false => Cause::Concert(Concert::SetBy(self.set_by)),
        };
        sum.add(
            cause,
            state.countries.tariffs[self.set_by][self.partner][good],
        );
        let rules = &defs.diplomacy;
        for (treaty, cut) in [
            (self.trade, rules.pacts.tariff_cut),
            (self.protection, rules.blocs.client_tariff_cut),
            (self.union, 1.0),
        ] {
            if let Some(treaty) = treaty {
                sum.scale(Cause::Treaty(treaty), 1.0 - cut);
            }
        }
        sum.total()
    }

    /// [`Customs::explain_rate`] of every good.
    pub(super) fn rates(&self, state: &State, defs: &Defs) -> Goods {
        let goods = defs.goods.ids();
        goods
            .map(|good| self.explain_rate(state, defs, good, None))
            .collect()
    }
}

/// The same for all countries, looked up once.
pub(crate) struct AllCustoms {
    blocs: Blocs,
    trade: BTreeMap<(CountryId, CountryId), TreatyId>,
}

impl AllCustoms {
    pub(crate) fn new(state: &State) -> Self {
        let mut trade = BTreeMap::new();
        for (id, treaty) in state.diplomacy.in_force() {
            if treaty.terms == TreatyTerms::Pact(Pact::Trade) {
                let [a, b] = treaty.countries;
                trade.entry((a.min(b), a.max(b))).or_insert(id);
            }
        }
        Self {
            blocs: Blocs::new(state),
            trade,
        }
    }

    pub(crate) fn blocs(&self) -> &Blocs {
        &self.blocs
    }

    pub(crate) fn between(&self, countries: [CountryId; 2]) -> Customs {
        let trade = |a: CountryId, b: CountryId| self.trade.get(&(a.min(b), a.max(b))).copied();
        Customs::of(&self.blocs, trade, countries)
    }
}

/// Share of the price that `importer` charges on a good from `partner`.
pub(crate) fn explain_tariff_rate(
    state: &State,
    defs: &Defs,
    countries: [CountryId; 2],
    good: GoodId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    Customs::between(state, countries).explain_rate(state, defs, good, out)
}

/// The mean over all goods of what the first country charges the second.
pub(super) fn average_rate(state: &State, defs: &Defs, countries: [CountryId; 2]) -> f64 {
    let rates = Customs::between(state, countries).rates(state, defs);
    rates.iter().sum::<f64>() / rates.len() as f64
}
