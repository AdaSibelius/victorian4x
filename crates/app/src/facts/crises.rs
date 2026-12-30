//! What the numbers of a conflict that has not come to war are called, and what is behind them.

use defs::{Bargain, Cause, Concert, CountryId, CrisisMeasure, Measure, WarId};

use super::Facts;

impl Facts<'_> {
    pub fn leader(self, war: WarId, side: usize) -> CountryId {
        self.snapshot.wars[war].sides[side].members[0]
    }

    /// Whether an ally of `country` called it for help and waits for an answer.
    pub fn is_called(self, war: WarId, country: CountryId) -> bool {
        let mut sides = self.snapshot.wars[war].sides.iter();
        sides.any(|side| side.called.contains(&country))
    }

    pub fn crisis_measure(self, measure: CrisisMeasure) -> String {
        let side_of = |war, side| self.country(self.leader(war, side));
        match measure {
            CrisisMeasure::PowerAt { country, .. } => {
                format!("Power that {} can bring there", self.country(country))
            }
            CrisisMeasure::PowerOfSide { war, side } => {
                format!("Power of the side of {}", side_of(war, side))
            }
            CrisisMeasure::Backing { war, side, country } => format!(
                "{} for the side of {}: joins from 0 on",
                self.country(country),
                side_of(war, side)
            ),
            CrisisMeasure::Settlement { war, side } => format!(
                "A deal without gains, for {}: signs from 0 on",
                side_of(war, side)
            ),
            CrisisMeasure::Offer { war, side } => format!(
                "The deal offered to {}: signs from 0 on",
                side_of(war, side)
            ),
            CrisisMeasure::Stake { demand, .. } => {
                format!("{}: worth in points", self.demand(demand))
            }
            CrisisMeasure::AnswerDays { .. } => "Days to agree to the deal".to_owned(),
            CrisisMeasure::Exhaustion { war, side } => {
                format!("Exhaustion of the side of {}", side_of(war, side))
            }
            CrisisMeasure::Agreement { country, .. } => format!(
                "{} on what its leader signed away: agrees from 0 on",
                self.country(country)
            ),
        }
    }

    pub fn concert(self, cause: Concert) -> String {
        let name = match cause {
            Concert::Days => "Days to get there",
            Concert::SeaLift => "Armies without ships to carry them",
            Concert::FleetsOnLand => "What fleets cannot do on land",
            Concert::ShareOfArmies => "Share of all armies, a quarter",
            Concert::ShareOfFleets => "Share of all fleets, a quarter",
            Concert::ShareOfWages => "Share of all wages, half",
            Concert::BetterRelations => "Better relations with this side",
            Concert::CalledByAlly => "Called by an ally",
            Concert::BalanceOfPower => "Balance of power",
            Concert::StayingOut => "Staying out of it",
            Concert::Signed(demand) => return format!("{}, if signed", self.demand(demand)),
            Concert::IfFought(demand) => {
                return format!("{}, by the odds of a war", self.demand(demand));
            }
            Concert::CostOfWar => "What a war would cost",
            Concert::PowerOf(country) => self.country(country),
            Concert::SetBy(leader) => {
                return format!("Set by {} for its customs union", self.country(leader));
            }
            Concert::Neighbors => "Neighbors",
            Concert::SelfReliance => "Its own weight against the protector's",
            Concert::Protected => "Under its protection already",
            Concert::MarketSize => "Size of its market",
            Concert::Frontiers => "Frontiers it leaves to them",
            Concert::NavalRace => "Naval race",
            Concert::UnpaidDebts => "Unpaid debts",
            Concert::FarAway => "No neighbor of either side",
            Concert::NoGreatPower => "No great power",
            Concert::Gunboats => "Fleets off the coast",
            Concert::Exhaustion => "Exhaustion by the war",
            Concert::OwnLosses => "Losses in battle",
            Concert::OwnTradeStopped => "Own trade stopped",
            Concert::BurdenOfLeading => "Burden of leading",
            Concert::OtherFollowers => "Others it leads already",
        };
        name.to_owned()
    }

    pub(super) fn crisis_measure_behind(self, measure: Measure, cause: Cause) -> Option<Measure> {
        let (Measure::Crisis(measure), Cause::Concert(cause)) = (measure, cause) else {
            return match (measure, cause) {
                (Measure::Crisis(CrisisMeasure::PowerAt { .. }), Cause::Formation(id)) => {
                    Some(Measure::Power(id))
                }
                (
                    Measure::Crisis(CrisisMeasure::Backing { war, side, .. }),
                    Cause::MilitaryStrength,
                ) => Some(Measure::Crisis(CrisisMeasure::PowerOfSide { war, side })),
                (
                    Measure::Standing(country),
                    Cause::Concert(Concert::ShareOfArmies | Concert::ShareOfFleets),
                ) => Some(Measure::NationalPower(country)),
                _ => None,
            };
        };
        let war = measure.war();
        Some(match (measure, cause) {
            (CrisisMeasure::PowerOfSide { .. }, Concert::PowerOf(country)) => {
                Measure::Crisis(CrisisMeasure::PowerAt { war, country })
            }
            (CrisisMeasure::Backing { side, .. }, Concert::BalanceOfPower) => {
                Measure::Crisis(CrisisMeasure::PowerOfSide { war, side })
            }
            (CrisisMeasure::Backing { side, country, .. }, Concert::BetterRelations) => {
                Measure::Relations(country, self.leader(war, side))
            }
            (
                CrisisMeasure::Settlement { .. } | CrisisMeasure::Offer { .. },
                Concert::Signed(demand) | Concert::IfFought(demand),
            ) => {
                let sides = &self.snapshot.wars[war].sides;
                let mut sides = sides.iter();
                let side = sides.position(|side| side.demands().contains(demand))?;
                Measure::Crisis(CrisisMeasure::Stake { war, side, demand })
            }
            _ => return None,
        })
    }

    /// What each side would get out of an offer, in words.
    pub fn bargain(self, offer: &Bargain) -> String {
        if offer.grants.is_empty() {
            return self.demands(&offer.asks);
        }
        if offer.asks.is_empty() {
            return format!("Nothing, and grants: {}", self.demands(&offer.grants));
        }
        let (asks, grants) = (self.demands(&offer.asks), self.demands(&offer.grants));
        format!("{asks}; in return for: {grants}")
    }
}
