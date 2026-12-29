//! People, by where they live, what they do, and whether they are free.

use defs::{IdVec, NodeId, PopId, ProfessionId};
use serde::{Deserialize, Serialize};

use super::{Census, Savings};

/// Workers of a pop that no building hired, by what they live on. The rest have nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Livings {
    /// Paid by the state to govern.
    pub office: f64,
    /// Paid by the state to teach.
    pub school: f64,
    pub army: f64,
    /// Paid by the people of the place.
    pub service: f64,
    /// On a plot. The land law says on what terms.
    pub land: f64,
    /// Paid by what a link earns.
    pub transport: f64,
    /// On a building site.
    pub building: f64,
}

/// Pounds for the last week that enslaved people worked for a building.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Unpaid {
    /// At the wage of free people.
    pub wages_due: f64,
    /// What they were given instead.
    pub keep: f64,
}

/// At most one pop of free and one of enslaved people per node and profession.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pops {
    pub node: IdVec<PopId, NodeId>,
    pub profession: IdVec<PopId, ProfessionId>,
    /// Held in slavery. Once freed, they join the free people of their trade, and this pop stays
    /// behind without anyone in it.
    pub enslaved: IdVec<PopId, bool>,
    /// People. Fractional, because births and migration move parts of a person per tick.
    pub size: IdVec<PopId, f64>,
    /// Pounds.
    pub wealth: IdVec<PopId, f64>,
    /// Pounds per worker and week, before tax. Enslaved people never see it.
    pub wage: IdVec<PopId, f64>,
    pub previous_wage: IdVec<PopId, f64>,
    /// Shortage (up to 1) or surplus (down to -1) of workers at the last wage adjustment.
    pub labor_scarcity: IdVec<PopId, f64>,
    /// Workers that buildings wanted last week.
    pub jobs: IdVec<PopId, f64>,
    /// Workers hired last week.
    pub employed: IdVec<PopId, f64>,
    /// What enslaved people were not paid last week.
    pub unpaid: IdVec<PopId, Unpaid>,
    /// What the others lived on last week.
    pub livings: IdVec<PopId, Livings>,
    /// Share of each basic need met last week, in the order of the profession's needs.
    pub basic: IdVec<PopId, Vec<f64>>,
    /// Multiple of each luxury need bought last week, in the order of the profession's needs.
    pub luxury: IdVec<PopId, Vec<f64>>,
    /// What changed `wealth` since the last weekly settlement began.
    pub savings: IdVec<PopId, Savings>,
    /// What changed `size` in the last monthly count.
    pub census: IdVec<PopId, Census>,
}
