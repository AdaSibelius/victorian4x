//! Designs, the yards that build them, and the fleets and armies made of them.

use std::collections::BTreeMap;

use defs::{
    BuildingId, CountryId, DesignId, FormationId, IdVec, Mission, NodeId, Parts, ProjectId,
};
use serde::{Deserialize, Serialize};

use super::Goods;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Forces {
    pub designs: Designs,
    /// The queue of each shipyard and arsenal. Only the first order receives materials and work.
    pub yards: BTreeMap<BuildingId, Vec<UnitOrder>>,
    pub formations: Formations,
}

/// Sound when they were saved, and unchanged since.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Designs {
    pub country: IdVec<DesignId, CountryId>,
    pub parts: IdVec<DesignId, Parts>,
}

/// Ships or armies under construction, which will form one formation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UnitOrder {
    /// Numbered together with the projects of nodes.
    pub id: ProjectId,
    pub design: DesignId,
    pub count: u16,
    /// Materials at the yard.
    pub delivered: Goods,
    /// Tons of displacement built, or soldiers equipped.
    pub work: f64,
}

/// Fleets and armies: one or more ships or armies of the same design.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Formations {
    pub country: IdVec<FormationId, CountryId>,
    pub design: IdVec<FormationId, DesignId>,
    pub count: IdVec<FormationId, u16>,
    /// Where it is, or where it left when it is under way.
    pub node: IdVec<FormationId, NodeId>,
    pub voyage: IdVec<FormationId, Option<Voyage>>,
    /// Supplies carried, and coal in the bunkers.
    pub stores: IdVec<FormationId, Goods>,
    /// Share of its soldiers or fighting power that battles have left, from 0 to 1.
    pub strength: IdVec<FormationId, f64>,
    /// Goods to make up for what it lost in battle.
    pub refit: IdVec<FormationId, Goods>,
    pub mission: IdVec<FormationId, Option<Mission>>,
    /// From 0 to 1.
    pub readiness: IdVec<FormationId, f64>,
    /// `None` until its first full day.
    pub last_day: IdVec<FormationId, Option<SupplyDay>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Voyage {
    pub to: NodeId,
    /// `days_elapsed` on the day it gets there.
    pub arrives: u64,
}

/// The circumstances of a day of supply. Readiness follows from them alone.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SupplyDay {
    /// Readiness on the day before.
    pub before: f64,
    pub needed: Goods,
    /// At most what was needed.
    pub used: Goods,
}
