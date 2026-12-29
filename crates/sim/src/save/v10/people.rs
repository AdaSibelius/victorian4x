//! People as version 10 knew them.

use defs::{IdVec, NodeId, PopId, ProfessionId};
use serde::Deserialize;

use crate::state::{Census, Livings, Pops, Savings, Unpaid};

#[derive(Deserialize)]
pub(super) struct PopsV10 {
    node: IdVec<PopId, NodeId>,
    profession: IdVec<PopId, ProfessionId>,
    enslaved: IdVec<PopId, bool>,
    size: IdVec<PopId, f64>,
    wealth: IdVec<PopId, f64>,
    wage: IdVec<PopId, f64>,
    previous_wage: IdVec<PopId, f64>,
    labor_scarcity: IdVec<PopId, f64>,
    jobs: IdVec<PopId, f64>,
    employed: IdVec<PopId, f64>,
    unpaid: IdVec<PopId, Unpaid>,
    livings: IdVec<PopId, LivingsV10>,
    basic: IdVec<PopId, Vec<f64>>,
    luxury: IdVec<PopId, Vec<f64>>,
    savings: IdVec<PopId, SavingsV10>,
    census: IdVec<PopId, Census>,
}

#[derive(Deserialize)]
struct LivingsV10 {
    office: f64,
    army: f64,
    service: f64,
    land: f64,
    transport: f64,
    building: f64,
}

#[derive(Deserialize)]
struct SavingsV10 {
    opening: f64,
    wages: f64,
    dividends: f64,
    freight: f64,
    state_pay: f64,
    service: f64,
    tax: f64,
    basic_needs: f64,
    luxuries: f64,
    services_bought: f64,
    building: f64,
    rent: f64,
    keep: f64,
    backing: f64,
    moved: f64,
}

impl PopsV10 {
    pub(super) fn migrate(self) -> Pops {
        let livings = self.livings.into_iter().map(|old| Livings {
            office: old.office,
            army: old.army,
            service: old.service,
            land: old.land,
            transport: old.transport,
            building: old.building,
            ..Livings::default()
        });
        let savings = self.savings.into_iter().map(|old| Savings {
            opening: old.opening,
            wages: old.wages,
            dividends: old.dividends,
            freight: old.freight,
            state_pay: old.state_pay,
            service: old.service,
            tax: old.tax,
            basic_needs: old.basic_needs,
            luxuries: old.luxuries,
            services_bought: old.services_bought,
            building: old.building,
            rent: old.rent,
            keep: old.keep,
            backing: old.backing,
            moved: old.moved,
            ..Savings::default()
        });
        Pops {
            livings: livings.collect(),
            savings: savings.collect(),
            node: self.node,
            profession: self.profession,
            enslaved: self.enslaved,
            size: self.size,
            wealth: self.wealth,
            wage: self.wage,
            previous_wage: self.previous_wage,
            labor_scarcity: self.labor_scarcity,
            jobs: self.jobs,
            employed: self.employed,
            unpaid: self.unpaid,
            basic: self.basic,
            luxury: self.luxury,
            census: self.census,
        }
    }
}
