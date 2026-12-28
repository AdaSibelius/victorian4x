//! Shape of `scenario.ron`: the world on the first day. See `schema.rs` for the type parameters.

use serde::{Deserialize, Serialize};

use crate::{
    BuildingTypeId, CountryId, Date, IdVec, LinkId, LinkModeId, MethodId, NodeId, ProfessionId,
    TechId,
};

/// The scenario as written: every reference is a key.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawScenario {
    pub(crate) start: Date,
    pub(crate) countries: Vec<CountryDef<String, String>>,
    pub(crate) nodes: Vec<NodeDef<String>>,
    pub(crate) links: Vec<LinkDef<String, String>>,
    pub(crate) buildings: Vec<StartBuilding<String, String, String>>,
    pub(crate) pops: Vec<StartPop<String, String>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scenario {
    pub start: Date,
    /// The first country listed is the default player.
    pub countries: IdVec<CountryId, CountryDef>,
    pub nodes: IdVec<NodeId, NodeDef>,
    pub links: IdVec<LinkId, LinkDef>,
    pub buildings: Vec<StartBuilding>,
    pub pops: Vec<StartPop>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountryDef<N = NodeId, T = TechId> {
    pub key: String,
    pub name: String,
    /// A node this country controls.
    pub capital: N,
    /// Pounds; negative is debt.
    pub treasury: f64,
    /// Techs known at the start, including everything they require.
    pub techs: Vec<T>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NodeDef<C = CountryId> {
    pub key: String,
    pub name: String,
    /// Schematic map coordinates: x grows east, y grows south.
    pub position: (f64, f64),
    pub control: Control<C>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Control<C = CountryId> {
    Country(C),
    /// Uncolonized: open to claims.
    Frontier,
}

/// Traffic runs both ways.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkDef<N = NodeId, L = LinkModeId> {
    pub from: N,
    pub to: N,
    pub mode: L,
    pub distance_km: f64,
    pub level: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartBuilding<N = NodeId, B = BuildingTypeId, M = MethodId> {
    pub node: N,
    pub building: B,
    /// One of the building's methods.
    pub method: M,
    pub level: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartPop<N = NodeId, P = ProfessionId> {
    pub node: N,
    pub profession: P,
    /// People.
    pub size: u32,
}
