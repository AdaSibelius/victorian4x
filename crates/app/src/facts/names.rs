//! Names of everything that can be selected.

use std::borrow::Cow;

use defs::{
    Arm, BuildingId, ComponentKind, CountryId, DesignId, DesignStat, FormationId, GoodId, LinkId,
    LinkPriority, Livelihood, NodeId, PopId, Posting, ProfessionId, ProjectId, Rate, TechBranch,
    Work,
};

use super::Facts;
use crate::selection::Subject;

impl<'a> Facts<'a> {
    pub fn country(self, id: CountryId) -> &'a str {
        &self.defs.scenario.countries[id].name
    }

    pub fn node(self, id: NodeId) -> &'a str {
        &self.defs.scenario.nodes[id].name
    }

    pub fn good(self, id: GoodId) -> &'a str {
        &self.defs.goods[id].name
    }

    /// Without its node.
    pub fn building_type(self, id: BuildingId) -> &'a str {
        &self.defs.buildings[self.snapshot.buildings[id].building_type].name
    }

    pub fn building(self, id: BuildingId) -> String {
        let node = self.node(self.snapshot.buildings[id].node);
        format!("{}, {node}", self.building_type(id))
    }

    /// Without its node.
    pub fn profession(self, id: PopId) -> Cow<'a, str> {
        let row = self.snapshot.pops[id];
        self.people_of(row.profession, row.enslaved)
    }

    /// The free or the enslaved ones of a profession.
    pub fn people_of(self, profession: ProfessionId, enslaved: bool) -> Cow<'a, str> {
        let name = &self.defs.professions[profession].name;
        if enslaved {
            format!("Enslaved {}", name.to_lowercase()).into()
        } else {
            name.into()
        }
    }

    pub fn pop(self, id: PopId) -> String {
        let node = self.node(self.snapshot.pops[id].node);
        format!("{}, {node}", self.profession(id))
    }

    pub fn link_mode(self, id: LinkId) -> &'a str {
        &self.defs.link_modes[self.defs.scenario.links[id].mode].name
    }

    /// Without its mode.
    pub fn link_ends(self, id: LinkId) -> String {
        let def = &self.defs.scenario.links[id];
        format!("{} – {}", self.node(def.from), self.node(def.to))
    }

    pub fn link(self, id: LinkId) -> String {
        format!("{} ({})", self.link_ends(id), self.link_mode(id))
    }

    pub fn design(self, id: DesignId) -> String {
        let num = id.0 + 1;
        let Some(row) = self.snapshot.designs.get(id) else {
            return format!("Design #{num}");
        };
        let lead = row
            .parts
            .iter()
            .find(|p| {
                matches!(
                    self.defs.components[p.component].kind,
                    ComponentKind::Hull { .. }
                )
            })
            .or_else(|| row.parts.iter().next());
        match lead {
            Some(part) => format!("#{num} {}", self.defs.components[part.component].name),
            None => format!("Design #{num}"),
        }
    }

    pub fn formation(self, id: FormationId) -> String {
        let num = id.0 + 1;
        let prefix = self
            .snapshot
            .formations
            .get(id)
            .and_then(|row| self.design_arm(row.design))
            .map_or("Formation", |arm| match arm {
                Arm::Ships => "Fleet",
                Arm::Armies => "Army",
            });
        format!("{prefix} {num}")
    }

    pub fn design_stat_name(self, stat: DesignStat) -> String {
        match stat {
            DesignStat::Load => "Component load, tons".to_owned(),
            DesignStat::Displacement => "Displacement, tons".to_owned(),
            DesignStat::Speed => "Speed, knots".to_owned(),
            DesignStat::CoalBurn => "Coal burn, tons/day".to_owned(),
            DesignStat::Bunkers => "Bunker capacity, tons".to_owned(),
            DesignStat::Range => "Full-bunker range, km".to_owned(),
            DesignStat::Armor => "Armor rating".to_owned(),
            DesignStat::Firepower => "Firepower".to_owned(),
            DesignStat::Soldiers => "Soldiers".to_owned(),
            DesignStat::Cost(good) => format!("{} cost", self.good(good)),
        }
    }

    /// Without the node that builds it.
    pub fn work(self, work: Work) -> String {
        match work {
            Work::Building { building_type, .. } => self.defs.buildings[building_type].name.clone(),
            Work::Link(link) => format!("Upgrade {}", self.link(link)),
        }
    }

    fn project_name(self, id: ProjectId) -> String {
        if let Some(row) = self.project(id) {
            return format!("{}, built at {}", self.work(row.work), self.node(row.node));
        }
        if let Some(order) = self.yard_order(id) {
            return format!(
                "{}× {}, {}",
                order.count,
                self.design(order.design),
                self.building(order.building)
            );
        }
        "Finished or cancelled project".to_owned()
    }

    pub fn subject(self, subject: Subject) -> String {
        match subject {
            Subject::Country(id) => self.country(id).to_owned(),
            Subject::Node(id) => self.node(id).to_owned(),
            Subject::Market(node, good) => format!("{} at {}", self.good(good), self.node(node)),
            Subject::Good(id) => self.good(id).to_owned(),
            Subject::Building(id) => self.building(id),
            Subject::Project(id) => self.project_name(id),
            Subject::Link(id) => self.link(id),
            Subject::Company(id) => self.company(id),
            Subject::Pop(id) => self.pop(id),
            Subject::InterestGroup(id) => self.defs.interest_groups[id].name.clone(),
            Subject::Tech(id) => self.defs.techs[id].name.clone(),
            Subject::Design(id) => self.design(id),
            Subject::Formation(id) => self.formation(id),
            Subject::Treaty(id) => self.treaty(id),
            Subject::War(id) => self.war(id),
            Subject::Front(id) => self.front(id),
            Subject::Draft(draft) => self.draft(draft),
            Subject::DraftStat(_, stat) => format!("Draft — {}", self.design_stat_name(stat)),
        }
    }
}

pub fn branch_name(branch: TechBranch) -> &'static str {
    match branch {
        TechBranch::Industry => "Industry",
        TechBranch::Society => "Society",
        TechBranch::Military => "Military and naval",
    }
}

pub fn posting_name(posting: Posting) -> &'static str {
    match posting {
        Posting::IncomeTax => "Income tax",
        Posting::PublicWages => "Public wages",
        Posting::PublicPurchases => "Public purchases",
        Posting::ConstructionMaterials => "Construction materials",
        Posting::StartupCapital => "Startup capital",
        Posting::Tariffs => "Tariffs",
        Posting::OfficialPay => "Pay of officials",
        Posting::SoldierPay => "Pay of soldiers",
        Posting::BuilderPay => "Pay of builders",
        Posting::LandTax => "Land tax",
        Posting::ComfortExcise => "Excise on comforts",
        Posting::NecessityExcise => "Excise on necessities",
        Posting::PortDues => "Port dues",
        Posting::BankProfit => "Profit of the bank",
        Posting::PoorRelief => "Poor relief",
        Posting::Schools => "Pay of teachers",
        Posting::Interest => "Interest on bonds",
        Posting::Borrowing => "Bonds sold",
        Posting::Repayment => "Bonds bought back",
        Posting::Reparations => "Reparations",
        Posting::ProfitTax => "Profit tax",
        Posting::StateDividends => "State share of dividends",
        Posting::Subsidies => "Subsidies for companies",
        Posting::CharterFees => "Charter fees",
    }
}

pub fn rate_name(rate: Rate) -> &'static str {
    match rate {
        Rate::IncomeTax => "Income tax",
        Rate::LandTax => "Land tax",
        Rate::Comforts => "Excise on comforts",
        Rate::Necessities => "Excise on necessities",
        Rate::PortDues => "Port dues per ton",
        Rate::PoorRelief => "Poor relief",
        Rate::Schools => "Teachers per 1,000",
        Rate::PriceGoal => "Price goal per year",
        Rate::ProfitTax => "Profit tax",
        Rate::Subsidy => "Subsidies for companies",
    }
}

/// Follows "living on".
pub fn living_name(living: Livelihood) -> &'static str {
    match living {
        Livelihood::Job => "jobs in buildings",
        Livelihood::Office => "office, teaching, and church",
        Livelihood::Army => "army pay",
        Livelihood::Service => "work for neighbors",
        Livelihood::Land => "their own plots",
        Livelihood::Property => "property",
        Livelihood::Transport => "transport",
        Livelihood::Building => "building",
        Livelihood::Rented => "rented plots",
        Livelihood::Serfdom => "plots they are bound to",
        Livelihood::Slavery => "their keep, enslaved",
    }
}

pub fn priority_name(priority: LinkPriority) -> &'static str {
    match priority {
        LinkPriority::Profit => "Profit",
        LinkPriority::Necessities => "Necessities",
        LinkPriority::Materials => "Materials",
    }
}
