//! Names of everything that can be selected, and of its numbers.

use defs::{
    Arm, BuildingId, ComponentKind, CountryId, DesignId, DesignStat, FormationId, GoodId, LinkId,
    LinkPriority, Measure, NodeId, PopId, Posting, ProjectId, TechBranch, Work,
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
    pub fn profession(self, id: PopId) -> &'a str {
        &self.defs.professions[self.snapshot.pops[id].profession].name
    }

    pub fn pop(self, id: PopId) -> String {
        let node = self.node(self.snapshot.pops[id].node);
        format!("{}, {node}", self.profession(id))
    }

    pub fn link_mode(self, id: LinkId) -> &'a str {
        &self.defs.link_modes[self.defs.scenario.links[id].mode].name
    }

    pub fn link(self, id: LinkId) -> String {
        let def = &self.defs.scenario.links[id];
        let (from, to) = (self.node(def.from), self.node(def.to));
        format!("{from} – {to} ({})", self.link_mode(id))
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
            Subject::Pop(id) => self.pop(id),
            Subject::InterestGroup(id) => self.defs.interest_groups[id].name.clone(),
            Subject::Tech(id) => self.defs.techs[id].name.clone(),
            Subject::Design(id) => self.design(id),
            Subject::Formation(id) => self.formation(id),
            Subject::DraftStat(_, stat) => format!("Draft — {}", self.design_stat_name(stat)),
        }
    }

    /// Without the subject it belongs to.
    pub fn measure(self, measure: Measure) -> String {
        let name = match measure {
            Measure::Price(..) => "Price",
            Measure::PriceOverBase(..) => "Price against base",
            Measure::Supply(..) => "Supply last week",
            Measure::Demand(..) => "Demand last week",
            Measure::Stock(..) => "Stock for sale",
            Measure::NetFlow(..) => "Net flow, 7 days",
            Measure::BuildingLevel(_) | Measure::LinkLevel(_) => "Level",
            Measure::Output(_, good) => {
                return format!("Output of {} last week", self.good(good));
            }
            Measure::Workers(_) => "Workers last week",
            Measure::EquipmentCondition(_) => "Equipment condition",
            Measure::Progress(_) => "Work done",
            Measure::Materials(_) => "Goods on site",
            Measure::LinkCapacity(_) => "Capacity, tons a week",
            Measure::LinkLoad(_) => "Load",
            Measure::FreightCost(_) => "Freight cost per ton",
            Measure::CongestionSurcharge(_) => "Congestion surcharge per ton",
            Measure::TransitDays(_) => "Transit days",
            Measure::PopSize(_) => "People",
            Measure::Wealth(_) => "Savings",
            Measure::StandardOfLiving(_) | Measure::NodeStandardOfLiving(_) => {
                "Standard of living, 0 to 20"
            }
            Measure::Wage(_) => "Wage per worker and week",
            Measure::Unemployment(_) | Measure::NationalUnemployment(_) => "Unemployment",
            Measure::Support(_, group) => {
                return format!("Leaning to {}", self.defs.interest_groups[group].name);
            }
            Measure::Population(_) => "Population",
            Measure::AverageStandardOfLiving(_) => "Average standard of living, 0 to 20",
            Measure::PriceIndex(_) => "Price index against base",
            Measure::NationalFreightLoad(_) => "Freight load",
            Measure::Treasury(_) => "Treasury",
            Measure::WeekNet(_) => "Net, this week",
            Measure::WeekPosted(_, posting) => {
                return format!("{}, this week", posting_name(posting));
            }
            Measure::YearNet(_) => "Net, 52 weeks",
            Measure::YearPosted(_, posting) => {
                return format!("{}, 52 weeks", posting_name(posting));
            }
            Measure::Debt(_) => "Debt",
            Measure::CreditLimit(_) => "Credit limit",
            Measure::CreditLeft(_) => "Credit left",
            Measure::IncomeTax(_) => "Income tax",
            Measure::TariffRate { partner, good, .. } => {
                let (good, partner) = (self.good(good), self.country(partner));
                return format!("Tariff on {good} from {partner}");
            }
            Measure::AverageTariff(_, good) => {
                return format!("Average tariff on {}", self.good(good));
            }
            Measure::RealWage(_) | Measure::GroupRealWage(..) => "Real wage",
            Measure::Clout(..) => "Clout",
            Measure::Approval(..) => "Approval",
            Measure::GroupLiving(..) => "Standard of living, 0 to 20",
            Measure::Unrest(_) => "Unrest",
            Measure::ResearchPoints(_) => "Research points per week",
            Measure::BranchPoints(_, branch) => {
                return format!("{} points per week", branch_name(branch));
            }
            Measure::TechProgress(..) => "Research progress",
            Measure::Bureaucracy(_) => "Bureaucracy to spare",
            Measure::YardWork(_) => "Yard output per day",
            Measure::DesignStat(_, stat) => return self.design_stat_name(stat),
            Measure::Readiness(_) => "Readiness",
            Measure::NationalReadiness(_) => "Average military readiness",
            Measure::Upkeep(_, good) => return format!("Weekly {} upkeep", self.good(good)),
            Measure::Stores(_, good) => return format!("{} stores filled", self.good(good)),
            Measure::Range(_) => "Range on board, km",
        };
        name.to_owned()
    }
}

pub fn branch_name(branch: TechBranch) -> &'static str {
    match branch {
        TechBranch::Industry => "Industry",
        TechBranch::Society => "Society",
        TechBranch::Military => "Military / Naval",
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
    }
}

pub fn priority_name(priority: LinkPriority) -> &'static str {
    match priority {
        LinkPriority::Profit => "Profit",
        LinkPriority::Necessities => "Necessities",
        LinkPriority::Materials => "Materials",
    }
}
