//! Everything that changes during a campaign, as one column per property.

mod budget;
mod companies;
mod diplomacy;
mod forces;
mod freight;
mod government;
mod ledger;
mod people;
mod places;
mod shipments;
mod start;
mod works;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use defs::{
    BuildingId, BuildingTypeId, CountryId, Date, GoodId, IdVec, IgId, Interrupt, LawSet, LogEntry,
    MethodId, NodeId, ProjectId, Rates, TechId, Work, WorldCommand,
};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

pub use budget::{Averages, Bank, Loan, PublicDebt};
pub use companies::{Accounts, Charter, Companies, Haulage, Site, Supply};
pub use defs::{TreatyPhase, TreatyTerms, WarPhase};
pub use diplomacy::{Deal, Diplomacy, Front, Role, Side, Treaty, War};
pub use forces::{Designs, Forces, Formations, SupplyDay, UnitOrder, Voyage};
pub use freight::{Depot, Duty, Leg, Links, Parcel, Shipment, Traffic};
pub use government::{Colony, ColonyMonth, Mood, Research, Standing};
pub use ledger::{Census, Ledger, Savings, Source};
pub use people::{Livings, Pops, Unpaid};
pub use shipments::Shipments;
pub(crate) use start::no_goods;

/// An amount or price of every good.
pub type Goods = IdVec<GoodId, f64>;

/// The state hash and saves cover every field in declaration order, so any change to this type
/// or the types in it changes the save format (see `save`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct State {
    pub date: Date,
    /// Days simulated since the campaign start.
    pub days_elapsed: u64,
    pub seed: u64,
    /// The only source of randomness. Drawing from it is part of the state.
    pub rng: ChaCha8Rng,
    /// Oldest first. Shared with published snapshots.
    pub log: Arc<Vec<LogEntry>>,
    /// Every accepted command, oldest first, including those waiting for the next tick.
    pub commands: Vec<LoggedCommand>,
    pub countries: Countries,
    pub nodes: Nodes,
    pub links: Links,
    pub shipments: Shipments,
    pub buildings: Buildings,
    pub pops: Pops,
    pub forces: Forces,
    pub diplomacy: Diplomacy,
    pub companies: Companies,
}

/// A command and the tick that applies it: `day` is `days_elapsed` once that tick is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoggedCommand {
    pub day: u64,
    pub command: WorldCommand,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Countries {
    /// Pounds. Changes only through [`Countries::post`].
    pub treasury: IdVec<CountryId, f64>,
    pub techs: IdVec<CountryId, BTreeSet<TechId>>,
    pub research: IdVec<CountryId, Research>,
    /// In force.
    pub laws: IdVec<CountryId, LawSet>,
    pub standing: IdVec<CountryId, IdVec<IgId, Standing>>,
    /// The share of a good's price charged when it is imported, by importer, country of origin,
    /// and good.
    pub tariffs: IdVec<CountryId, IdVec<CountryId, Goods>>,
    /// Taxes and what else a government sets a number for.
    pub rates: IdVec<CountryId, Rates>,
    /// Whether the treasury sets them itself.
    pub automated: IdVec<CountryId, bool>,
    /// What changed the treasury since the last weekly settlement began.
    pub ledger: IdVec<CountryId, Ledger>,
    pub averages: IdVec<CountryId, Averages>,
    pub debt: IdVec<CountryId, PublicDebt>,
    pub bank: IdVec<CountryId, Bank>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Nodes {
    /// `None` is an uncolonized frontier.
    pub owner: IdVec<NodeId, Option<CountryId>>,
    pub market: IdVec<NodeId, Market>,
    /// The price level of the country that owned a node when it was last looked up, and at
    /// frontiers the mean of all countries.
    pub level: IdVec<NodeId, f64>,
    /// This year's crop yield relative to a normal year.
    pub harvest: IdVec<NodeId, f64>,
    /// Construction queue. Only the first project receives materials and work.
    pub projects: IdVec<NodeId, Vec<Project>>,
    /// Projects and orders for units ever queued anywhere. The next one takes this number as its
    /// ID.
    pub projects_queued: u32,
    /// Goods for sale that were made elsewhere.
    pub depot: IdVec<NodeId, Depot>,
    /// Tons loaded and landed by ships.
    pub berths: IdVec<NodeId, Traffic>,
    /// On frontiers only.
    pub colony: IdVec<NodeId, Option<Colony>>,
}

/// The last weekly clearing of a node's market.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Market {
    /// Pounds per unit, for this week's sales and until the next clearing.
    pub price: Goods,
    pub previous_price: Goods,
    /// Normal prices as a multiple of base prices.
    pub level: f64,
    /// Units offered: everything in the stores of local producers and in the depot.
    pub supply: Goods,
    /// Units ordered by buyers who could pay last week's price.
    pub demand: Goods,
    /// Units that changed hands.
    pub sold: Goods,
    /// The supply by the building that made it. Traces of nothing are left out.
    pub offers: BTreeMap<(GoodId, BuildingId), f64>,
    /// The demand by class of order, in the order they are served (ADR-006).
    pub orders: [Goods; 5],
}

/// One level of a building or link under construction.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub id: ProjectId,
    pub work: Work,
    /// Materials and equipment on site.
    pub delivered: Goods,
    pub days_worked: u32,
    /// Days for which a crew has been paid in advance and that it has not worked yet.
    pub days_paid: f64,
    /// Pounds that owners set aside for it. The state pays for a project without any.
    pub purse: Option<f64>,
}

impl State {
    /// Write down what happens today.
    pub(crate) fn report(&mut self, interrupt: Interrupt) {
        let date = self.date;
        Arc::make_mut(&mut self.log).push(LogEntry { date, interrupt });
    }

    /// The node whose queue holds a project, and its place in it.
    pub fn find_project(&self, project: ProjectId) -> Option<(NodeId, usize)> {
        self.nodes.projects.ids().find_map(|node| {
            let mut queue = self.nodes.projects[node].iter();
            queue.position(|p| p.id == project).map(|at| (node, at))
        })
    }

    /// The shipyard or arsenal whose queue holds an order for units, and its place in it.
    pub fn find_unit_order(&self, order: ProjectId) -> Option<(BuildingId, usize)> {
        self.forces.yards.iter().find_map(|(yard, queue)| {
            let at = queue.iter().position(|o| o.id == order);
            at.map(|at| (*yard, at))
        })
    }

    pub fn in_transit(&self) -> impl Iterator<Item = &Shipment> {
        let today = self.days_elapsed;
        self.shipments.iter().filter(move |s| s.arrives > today)
    }

    /// Where a building keeps what it sells at a node: in its own store at home, in the depot
    /// elsewhere.
    pub(crate) fn store_at(&mut self, node: NodeId, good: GoodId, owner: BuildingId) -> &mut f64 {
        if self.buildings.node[owner] == node {
            &mut self.buildings.outputs[owner][good]
        } else {
            self.nodes.depot[node].entry((good, owner)).or_default()
        }
    }

    pub(crate) fn building_at(
        &self,
        node: NodeId,
        building_type: BuildingTypeId,
    ) -> Option<BuildingId> {
        let buildings = &self.buildings;
        buildings
            .node
            .ids()
            .find(|id| buildings.node[*id] == node && buildings.building_type[*id] == building_type)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Buildings {
    pub node: IdVec<BuildingId, NodeId>,
    pub building_type: IdVec<BuildingId, BuildingTypeId>,
    pub method: IdVec<BuildingId, MethodId>,
    pub level: IdVec<BuildingId, u32>,
    /// Pounds.
    pub cash: IdVec<BuildingId, f64>,
    /// Goods bought and not used yet.
    pub inputs: IdVec<BuildingId, Goods>,
    /// Goods made and not sold yet.
    pub outputs: IdVec<BuildingId, Goods>,
    /// Equipment in use. Wears down every month.
    pub equipment: IdVec<BuildingId, Goods>,
    /// Equipment waiting for a method switch. Does not wear.
    pub buffer: IdVec<BuildingId, Goods>,
    /// The method the building switches to once `buffer` holds its equipment.
    pub pending: IdVec<BuildingId, Option<MethodId>>,
    /// `None` until the first weekly production.
    pub last_run: IdVec<BuildingId, Option<Run>>,
}

/// The circumstances of a week of production. Output follows from them alone.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Run {
    pub method: MethodId,
    pub level: u32,
    /// Applies to crops only.
    pub harvest: f64,
    /// Share of the jobs filled.
    pub staffing: f64,
    /// Share of the inputs wanted by the staff at work that was in store.
    pub input_fill: f64,
    /// Share of the required equipment installed.
    pub equipment_factor: f64,
}
