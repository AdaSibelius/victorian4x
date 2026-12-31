//! Figures that have a value and still say nothing about the world, so that no screen shows them.

use defs::{GoodId, Measure, NodeId};

use super::Facts;
use crate::alerts::FIRST_WORKDAY;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blank {
    /// Everyone would seem to be without a living until work is counted for the first time.
    NotCounted,
    /// Without supply and demand, a price is only what it would start from.
    Untraded,
    /// What lenders would ask for if there were any.
    NobodyLends,
}

impl Blank {
    /// What to tell a player who asks.
    pub fn reason(self) -> &'static str {
        match self {
            Self::NotCounted => "It is counted at the first market, a week after the start.",
            Self::Untraded => {
                "Nobody offered or wanted it last week. Its price would start from this:"
            }
            Self::NobodyLends => "Nobody lends to this state now.",
        }
    }
}

impl Facts<'_> {
    pub fn blank(self, measure: Measure) -> Option<Blank> {
        let (blank, applies) = match measure {
            Measure::Unemployment(_) | Measure::NationalUnemployment(_) | Measure::LivingBy(..) => {
                let is_early = self.snapshot.days_elapsed < FIRST_WORKDAY;
                (Blank::NotCounted, is_early)
            }
            Measure::Price(node, good) | Measure::PriceOverNormal(node, good) => {
                (Blank::Untraded, self.is_untraded(node, good))
            }
            Measure::InterestAsked(country) => {
                (Blank::NobodyLends, self.no_credit(country).is_some())
            }
            _ => return None,
        };
        applies.then_some(blank)
    }

    /// The value of a figure that says something.
    pub fn telling_value(self, measure: Measure) -> Option<f64> {
        let value = self.value(measure)?;
        self.blank(measure).is_none().then_some(value)
    }

    pub fn is_untraded(self, node: NodeId, good: GoodId) -> bool {
        let is_zero = |measure| self.value(measure) == Some(0.0);
        is_zero(Measure::Demand(node, good)) && is_zero(Measure::Supply(node, good))
    }
}
