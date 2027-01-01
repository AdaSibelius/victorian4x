//! Shape of `scenario.ron`: the world on the first day. See `schema.rs` for the type parameters.

use serde::{Deserialize, Serialize};

use crate::{
    BuildingTypeId, CountryId, Date, IdVec, LawId, LinkId, LinkModeId, MethodId, NodeId, Parts,
    ProfessionId, Rate, TechId,
};

/// The scenario as written: every reference is a key.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawScenario {
    pub(crate) start: Date,
    #[serde(default)]
    pub(crate) player: Option<String>,
    pub(crate) countries: Vec<CountryDef<String, String, String, String>>,
    pub(crate) nodes: Vec<NodeDef<String>>,
    pub(crate) links: Vec<LinkDef<String, String>>,
    pub(crate) buildings: Vec<StartBuilding<String, String, String>>,
    pub(crate) pops: Vec<StartPop<String, String>>,
    #[serde(default)]
    pub(crate) forces: Vec<RawForce>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scenario {
    pub start: Date,
    /// The country that waits for a player's commands. All others act on their own, and so does
    /// every country when nobody plays. Whoever starts a campaign may choose another one.
    pub player: Option<CountryId>,
    pub countries: IdVec<CountryId, CountryDef>,
    pub nodes: IdVec<NodeId, NodeDef>,
    pub links: IdVec<LinkId, LinkDef>,
    pub buildings: Vec<StartBuilding>,
    pub pops: Vec<StartPop>,
    pub forces: Vec<StartForce>,
}

/// Played by nobody, so that every country governs itself.
const NOBODY: &str = "nobody";

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("nobody can play `{chosen}`: choose {countries}, or {NOBODY}")]
pub struct NoSuchCountry {
    chosen: String,
    /// Keys, separated by commas.
    countries: String,
}

impl Scenario {
    /// Hand the country with this key to the player, or no country to `nobody`. The definitions of a
    /// campaign say who plays, so choose before it starts.
    pub fn choose_player(&mut self, chosen: &str) -> Result<(), NoSuchCountry> {
        let mut countries = self.countries.ids();
        let country = countries.find(|id| self.countries[*id].key == chosen);
        if country.is_none() && chosen != NOBODY {
            let keys: Vec<_> = self.countries.iter().map(|def| def.key.as_str()).collect();
            return Err(NoSuchCountry {
                chosen: chosen.to_owned(),
                countries: keys.join(", "),
            });
        }
        self.player = country;
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountryDef<N = NodeId, T = TechId, L = LawId, C = CountryId> {
    pub key: String,
    pub name: String,
    /// A node this country controls.
    pub capital: N,
    /// Pounds.
    pub treasury: f64,
    /// Techs known at the start, including everything they require.
    pub techs: Vec<T>,
    /// In force here at the start instead of the usual ones of their kinds.
    #[serde(default = "Vec::new")]
    pub laws: Vec<L>,
    /// Set here at the start instead of the usual rates in `budget.ron`.
    #[serde(default)]
    pub rates: Vec<(Rate, f64)>,
    /// Pounds that the state owes at the start, by the country whose owners lent them. Nobody gets
    /// any money for them on the first day.
    #[serde(default = "Vec::new")]
    pub debts: Vec<(C, f64)>,
    /// What the state takes in and spends at the start. Where nobody measured it, the state counts as
    /// one that spends what it earns and has just the reserve it wants.
    #[serde(default)]
    pub weekly: Option<WeeklyBudget>,
}

/// Pounds a week, without loans and what pays them back.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeeklyBudget {
    pub revenue: f64,
    /// Without what the state builds.
    pub regular_spending: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NodeDef<C = CountryId> {
    pub key: String,
    pub name: String,
    /// Schematic map coordinates: x grows east, y grows south.
    pub position: (f64, f64),
    pub control: Control<C>,
    /// Workers who can live off a piece of land of their own here.
    #[serde(default)]
    pub plots: u32,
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
    /// Held in slavery, which the laws of the place have to allow.
    #[serde(default)]
    pub enslaved: bool,
}

/// Parts as written: keys of components, and how many of each.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawForce {
    pub(crate) node: String,
    pub(crate) parts: Vec<(String, u16)>,
    pub(crate) count: u16,
}

/// A fleet or army of the country that controls the node.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct StartForce {
    pub node: NodeId,
    /// Of one ship or army, all of them known to the country.
    pub parts: Parts,
    /// Ships or armies.
    pub count: u16,
}
