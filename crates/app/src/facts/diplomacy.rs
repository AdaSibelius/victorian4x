//! Names of treaties, wars, and what is demanded in them, and what others would answer.

use defs::{
    Cause, CountryId, Demand, Demands, Figure, FrontId, Measure, Mission, NodeId, Pact, Term,
    TreatyId, TreatyPhase, TreatyRow, TreatyTerms, WarId, WarPhase, WarRow,
};

use super::Facts;

/// Demands that the player is still putting together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DraftDemands {
    pub target: CountryId,
    /// `None` before a war: then they start a diplomatic play.
    pub war: Option<WarId>,
    pub demands: Demands,
}

pub fn pact_name(pact: Pact) -> &'static str {
    match pact {
        Pact::Trade => "Trade",
        Pact::Transit => "Transit",
        Pact::Defense => "Defense",
        Pact::Alliance => "Alliance",
        Pact::Protection => "Protection",
        Pact::CustomsUnion => "Customs union",
        Pact::Partition => "Partition",
    }
}

impl<'a> Facts<'a> {
    pub fn rivals(self) -> impl Iterator<Item = CountryId> + 'a {
        let countries = self.defs.scenario.countries.ids();
        countries.filter(move |country| Some(*country) != self.player())
    }

    /// Treaties and proposals between two countries that are not over.
    pub fn treaties_between(
        self,
        a: CountryId,
        b: CountryId,
    ) -> impl Iterator<Item = (TreatyId, &'a TreatyRow)> {
        let treaties = &self.snapshot.treaties;
        let all = treaties.ids().map(move |id| (id, &treaties[id]));
        all.filter(move |(_, row)| {
            row.phase != TreatyPhase::Over
                && row.countries.contains(&a)
                && row.countries.contains(&b)
        })
    }

    /// The play or war that a country has a part in now, and its side.
    pub fn conflict_of(self, country: CountryId) -> Option<(WarId, usize)> {
        let wars = &self.snapshot.wars;
        wars.ids().find_map(|id| {
            let side = wars[id].side_of(country)?;
            (wars[id].phase != WarPhase::Over).then_some((id, side))
        })
    }

    /// The play or war with the player on one side and `other` on the other.
    pub fn conflict_with(self, other: CountryId) -> Option<(WarId, usize)> {
        let (war, side) = self.conflict_of(self.player()?)?;
        let theirs = self.snapshot.wars[war].side_of(other)?;
        (theirs != side).then_some((war, side))
    }

    /// Whether a war is being fought, and not only threatened or over.
    pub fn is_fought(self, war: WarId) -> bool {
        matches!(self.snapshot.wars[war].phase, WarPhase::Fought { .. })
    }

    /// Why one country cannot make demands of the other now.
    pub fn peace_kept_by(self, country: CountryId, target: CountryId) -> Option<String> {
        for party in [country, target] {
            if self.conflict_of(party).is_some() {
                return Some(format!("{} is already in a conflict", self.country(party)));
            }
        }
        let mut treaties = self.treaties_between(country, target);
        let binding = treaties.find(|(_, row)| {
            let binds = matches!(
                row.terms,
                TreatyTerms::Truce
                    | TreatyTerms::Pact(Pact::Defense | Pact::Alliance | Pact::Protection)
            );
            binds && matches!(row.phase, TreatyPhase::InForce { .. })
        });
        binding.map(|(_, row)| format!("{} in force", self.terms(row.terms)))
    }

    /// Everything that the player could demand of another country now.
    pub fn demandable(self, target: CountryId) -> Vec<Demand> {
        let player = self.player();
        let figures = self.snapshot.figures.keys();
        figures
            .filter_map(|measure| match measure {
                Measure::DemandCost {
                    country,
                    target: of,
                    demand,
                } if Some(*country) == player && *of == target => Some(*demand),
                _ => None,
            })
            .collect()
    }

    /// The number from which the answer to a draft starts, before anything is demanded.
    pub fn answer_before(self, draft: DraftDemands) -> Option<Measure> {
        let country = self.player()?;
        let target = draft.target;
        Some(match draft.war {
            Some(war) => Measure::PeaceAcceptance {
                war,
                side: self.snapshot.wars.get(war)?.side_of(target)?,
            },
            None => Measure::Submission { country, target },
        })
    }

    /// What the other side makes of a draft: the same number as before, less the cost of each
    /// demand. From 0 on, it agrees.
    pub fn answer_to(self, draft: DraftDemands) -> Option<Figure> {
        let country = self.player()?;
        let mut answer = self.figure(self.answer_before(draft)?)?.clone();
        for demand in draft.demands.iter() {
            let cost = Measure::DemandCost {
                country,
                target: draft.target,
                demand,
            };
            let amount = -self.value(cost)?;
            answer.value += amount;
            answer.terms.push(Term {
                cause: Cause::Demanded(demand),
                factor: None,
                amount,
            });
        }
        Some(answer)
    }

    pub fn demand(self, demand: Demand) -> String {
        match demand {
            Demand::Cession(node) => format!("Cession of {}", self.node(node)),
            Demand::TreatyPort(node) => format!("Treaty port at {}", self.node(node)),
            Demand::Reparations => "Reparations".to_owned(),
            Demand::DebtService => "Tariffs for its debts".to_owned(),
        }
    }

    pub fn demands(self, demands: &Demands) -> String {
        let list: Vec<_> = demands.iter().map(|demand| self.demand(demand)).collect();
        if list.is_empty() {
            return "Everything as it was before".to_owned();
        }
        list.join(", ")
    }

    pub fn terms(self, terms: TreatyTerms) -> String {
        match terms {
            TreatyTerms::Pact(pact) => format!("{} pact", pact_name(pact)),
            TreatyTerms::TreatyPort(node) => format!("Treaty port at {}", self.node(node)),
            TreatyTerms::Reparations => "Reparations".to_owned(),
            TreatyTerms::DebtService => "Tariffs for debts".to_owned(),
            TreatyTerms::Truce => "Truce".to_owned(),
        }
    }

    pub fn treaty(self, id: TreatyId) -> String {
        let row = &self.snapshot.treaties[id];
        let [first, second] = row.countries.map(|country| self.country(country));
        let terms = self.terms(row.terms);
        match row.terms {
            TreatyTerms::Pact(_) | TreatyTerms::Truce => format!("{terms}, {first} and {second}"),
            TreatyTerms::TreatyPort(_) => format!("{terms}, held by {first}"),
            TreatyTerms::Reparations | TreatyTerms::DebtService => {
                format!("{terms}, paid by {second} to {first}")
            }
        }
    }

    pub fn members(self, war: &WarRow, side: usize) -> String {
        let members = war.sides[side].members.iter();
        let names: Vec<_> = members.map(|country| self.country(*country)).collect();
        names.join(" and ")
    }

    pub fn war(self, id: WarId) -> String {
        let row = &self.snapshot.wars[id];
        let [first, second] = [0, 1].map(|side| self.members(row, side));
        match row.phase {
            WarPhase::Play { .. } | WarPhase::Conference { .. } => {
                format!("Demands of {first} on {second}")
            }
            WarPhase::Fought { .. } | WarPhase::Over => format!("War, {first} against {second}"),
        }
    }

    pub fn front(self, id: FrontId) -> String {
        let [first, second] = self.snapshot.fronts[id].ends.map(|node| self.node(node));
        format!("Front {first} – {second}")
    }

    /// The node at the far end of a front, as `country` sees it.
    pub fn front_goal(self, id: FrontId, country: CountryId) -> Option<NodeId> {
        let front = &self.snapshot.fronts[id];
        let side = self.snapshot.wars[front.war].side_of(country)?;
        Some(front.ends[1 - side])
    }

    pub fn mission(self, mission: Mission, country: CountryId) -> String {
        match mission {
            Mission::Front(front) => match self.front_goal(front, country) {
                Some(node) => format!("Attack {}", self.node(node)),
                None => self.front(front),
            },
            Mission::SeaLane(lane) => {
                let def = &self.defs.scenario.links[lane];
                format!("Patrol {} – {}", self.node(def.from), self.node(def.to))
            }
        }
    }
}
