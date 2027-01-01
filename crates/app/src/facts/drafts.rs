//! What others would answer to something that the player is still putting together.

use defs::{
    Cause, Concert, CountryId, CrisisMeasure, Demand, Demands, Figure, Measure, NodeId, Term, WarId,
};

use super::Facts;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Draft {
    Demands(DraftDemands),
    Deal(DraftDeal),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DraftDemands {
    pub target: CountryId,
    /// `None` before a war: then they start a diplomatic play.
    pub war: Option<WarId>,
    pub demands: Demands,
}

/// What each side would get at a conference, as one of them sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DraftDeal {
    pub war: WarId,
    pub seen_by: usize,
    pub gains: [Demands; 2],
}

impl Draft {
    pub fn is_about(self, node: NodeId) -> bool {
        let names = |demands: &Demands| demands.iter().any(|demand| demand.node() == Some(node));
        match self {
            Self::Demands(draft) => names(&draft.demands),
            Self::Deal(draft) => draft.gains.iter().any(names),
        }
    }
}

impl<'a> Facts<'a> {
    pub fn draft(self, draft: Draft) -> String {
        match draft {
            Draft::Demands(draft) => format!("Draft — Demands on {}", self.country(draft.target)),
            Draft::Deal(draft) => {
                let judge = self.leader(draft.war, draft.seen_by);
                format!("Draft — Deal, as {} sees it", self.country(judge))
            }
        }
    }

    /// The answer, which is yes from 0 on, and a number in the same unit.
    pub fn answer_to(self, draft: Draft) -> Option<(Measure, Figure<'a>)> {
        match draft {
            Draft::Demands(draft) => self.answer_to_demands(draft),
            Draft::Deal(draft) => self.answer_to_deal(draft),
        }
    }

    /// The same number as before anything is demanded, less the cost of each demand.
    fn answer_to_demands(self, draft: DraftDemands) -> Option<(Measure, Figure<'a>)> {
        let (country, target) = (self.player()?, draft.target);
        let before = match draft.war {
            Some(war) => Measure::PeaceAcceptance {
                war,
                side: self.snapshot.wars.get(war)?.side_of(target)?,
            },
            None => Measure::Submission { country, target },
        };
        let mut answer = self.figure(before)?;
        for demand in draft.demands.iter() {
            let cost = Measure::DemandCost {
                country,
                target,
                demand,
            };
            add(&mut answer, Cause::Demanded(demand), -self.value(cost)?);
        }
        Some((before, answer))
    }

    /// The same number as for a deal without gains, with what each demand is worth.
    fn answer_to_deal(self, draft: DraftDeal) -> Option<(Measure, Figure<'a>)> {
        let (war, seen_by) = (draft.war, draft.seen_by);
        let before = Measure::Crisis(CrisisMeasure::Settlement {
            war,
            leader: self.leader(war, seen_by),
        });
        let mut answer = self.figure(before)?;
        for (side, sign) in [(seen_by, 1.0), (1 - seen_by, -1.0)] {
            for demand in draft.gains[side].iter() {
                let worth = self.stake(war, side, demand)?;
                let cause = Cause::Concert(Concert::Signed(demand));
                add(&mut answer, cause, sign * worth);
            }
        }
        Some((before, answer))
    }

    fn stake(self, war: WarId, side: usize, demand: Demand) -> Option<f64> {
        let leader = self.leader(war, side);
        self.value(Measure::Stake {
            war,
            leader,
            demand,
        })
    }
}

fn add(answer: &mut Figure<'_>, cause: Cause, amount: f64) {
    answer.value += amount;
    answer.terms.to_mut().push(Term {
        cause,
        factor: None,
        amount,
    });
}
