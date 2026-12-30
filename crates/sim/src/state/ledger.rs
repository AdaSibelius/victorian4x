//! The treasury and the purses of pops, with the entries that explain them.

use std::collections::BTreeMap;

use defs::{BuildingId, Cause, CompanyId, CountryId, FormationId, NodeId, PopId, Posting};
use serde::{Deserialize, Serialize};

use super::{Averages, Countries, Pops};

/// Pounds. The treasury is `opening` and everything `posted`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ledger {
    pub opening: f64,
    /// Income is positive, spending negative; one amount per [`Posting`], in their order.
    pub posted: [f64; Posting::ALL.len()],
    /// The same amounts, except tariffs, by whom they came from or went to. Shipments explain
    /// tariffs.
    pub sources: BTreeMap<(Posting, Source), f64>,
}

/// The other side of a treasury posting.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Source {
    Pop(PopId),
    Building(BuildingId),
    /// A building site.
    Node(NodeId),
    Formation(FormationId),
    /// Payer or receiver of reparations, or where those who lent to the state live.
    Country(CountryId),
    /// Owners who pay interest on the notes of the country's bank.
    Bank,
    Company(CompanyId),
}

impl Source {
    /// The first and the last in their order.
    pub(crate) const ENDS: [Self; 2] = [Self::Pop(PopId(0)), Self::Company(CompanyId(u32::MAX))];
}

impl Source {
    pub(crate) fn cause(self, posting: Posting) -> Cause {
        match self {
            Self::Pop(pop) => Cause::Pop(pop),
            Self::Building(building) => Cause::Building(building),
            Self::Node(node) => Cause::Node(node),
            Self::Formation(formation) => Cause::Formation(formation),
            Self::Country(country) => match posting {
                Posting::Borrowing | Posting::Repayment | Posting::Interest => {
                    Cause::LentBy(country)
                }
                _ => Cause::Reparations(country),
            },
            Self::Bank => Cause::BankLoans,
            Self::Company(company) => Cause::Company(company),
        }
    }
}

impl Countries {
    pub(crate) fn post(
        &mut self,
        country: CountryId,
        posting: Posting,
        source: Source,
        pounds: f64,
    ) {
        self.post_total(country, posting, pounds);
        let sources = &mut self.ledger[country].sources;
        *sources.entry((posting, source)).or_default() += pounds;
    }

    pub(crate) fn post_tariff(&mut self, country: CountryId, pounds: f64) {
        self.post_total(country, Posting::Tariffs, pounds);
    }

    fn post_total(&mut self, country: CountryId, posting: Posting, pounds: f64) {
        self.treasury[country] += pounds;
        self.ledger[country].posted[posting as usize] += pounds;
    }

    pub(crate) fn open_ledgers(&mut self) {
        for (ledger, treasury) in self.ledger.iter_mut().zip(self.treasury.iter()) {
            *ledger = Ledger::opening(*treasury);
        }
    }
}

impl Ledger {
    /// The week that it covers, as if all weeks were like it.
    pub(crate) fn averages(&self) -> Averages {
        let of = |wanted: fn(Posting) -> bool, sign: f64| -> f64 {
            let postings = Posting::ALL.into_iter().filter(|posting| wanted(*posting));
            let pounds = postings.map(|posting| sign * self.posted[posting as usize]);
            pounds.filter(|pounds| *pounds > 0.0).sum()
        };
        Averages {
            revenue: of(Posting::is_lasting, 1.0),
            regular_spending: of(Posting::is_regular, -1.0),
        }
    }

    pub(crate) fn opening(treasury: f64) -> Self {
        Self {
            opening: treasury,
            ..Self::default()
        }
    }
}

/// Pounds. What a pop owns is the sum of all fields; spending is negative.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Savings {
    /// When the last weekly settlement began.
    pub opening: f64,
    pub wages: f64,
    pub dividends: f64,
    pub freight: f64,
    /// From the state, for officials, teachers, and soldiers.
    pub state_pay: f64,
    /// For work done for the people of the place.
    pub service: f64,
    pub tax: f64,
    pub land_tax: f64,
    /// On top of what purchases cost.
    pub excise: f64,
    /// From the state, for those without a living.
    pub relief: f64,
    pub basic_needs: f64,
    pub luxuries: f64,
    /// Paid to local people for their work.
    pub services_bought: f64,
    /// For work on building sites.
    pub building: f64,
    /// For plots: received by landlords, paid by those who live on them.
    pub rent: f64,
    /// Given to enslaved people to live on, by those who hold them.
    pub keep: f64,
    /// Put into businesses and projects, less what came back from those given up.
    pub backing: f64,
    /// From states for their bonds, less what was lent to them.
    pub lent: f64,
    /// From states, on their bonds.
    pub interest: f64,
    /// From the bank, less what was paid back and the interest on it.
    pub bank: f64,
    /// Brought along by newcomers, less taken along by leavers.
    pub moved: f64,
}

/// People. The size of a pop is the sum of all fields; losses are negative.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Census {
    /// On the last day of the month before.
    pub before: f64,
    pub moved: f64,
    /// Learned this trade, less those who left it for another.
    pub retrained: f64,
    pub births: f64,
    pub deaths: f64,
    pub hunger_deaths: f64,
    /// Came from abroad for a plot, less those who left for one.
    pub emigrated: f64,
    /// Freed from slavery: they left one pop for the other.
    pub freed: f64,
}

impl Savings {
    pub(crate) fn opening(wealth: f64) -> Self {
        Self {
            opening: wealth,
            ..Self::default()
        }
    }
}

impl Census {
    pub(crate) fn before(size: f64) -> Self {
        Self {
            before: size,
            ..Self::default()
        }
    }
}

impl Pops {
    pub(crate) fn open_savings(&mut self) {
        self.savings = self.wealth.iter().copied().map(Savings::opening).collect();
    }

    pub(crate) fn open_census(&mut self) {
        self.census = self.size.iter().copied().map(Census::before).collect();
    }
}
