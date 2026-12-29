//! Everything that changes during a campaign, as one column per property.

mod diplomacy;
mod forces;
mod freight;
mod government;
mod ledger;
mod places;
mod shipments;
mod start;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use defs::{
    BuildingId, BuildingTypeId, CountryId, Date, GoodId, IdVec, IgId, Interrupt, LawSet, LogEntry,
    MethodId, NodeId, PopId, ProfessionId, ProjectId, TechId, Work, WorldCommand,
};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

pub use defs::{TreatyPhase, TreatyTerms, WarPhase};
pub use diplomacy::{Diplomacy, Front, Role, Side, Treaty, War};
pub use forces::{Designs, Forces, Formations, SupplyDay, UnitOrder, Voyage};
pub use freight::{Depot, Duty, Leg, Links, Parcel, Shipment, Traffic};
pub use government::{Colony, ColonyMonth, Mood, Research, Standing};
pub use ledger::{Census, Ledger, Savings, Source};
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
}

/// A command and the tick that applies it: `day` is `days_elapsed` once that tick is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoggedCommand {
    pub day: u64,
    pub command: WorldCommand,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Countries {
    /// Pounds; negative is debt. Changes only through [`Countries::post`].
    pub treasury: IdVec<CountryId, f64>,
    pub techs: IdVec<CountryId, BTreeSet<TechId>>,
    pub research: IdVec<CountryId, Research>,
    /// In force.
    pub laws: IdVec<CountryId, LawSet>,
    pub standing: IdVec<CountryId, IdVec<IgId, Standing>>,
    /// The share of a good's price charged when it is imported, by importer, country of origin,
    /// and good.
    pub tariffs: IdVec<CountryId, IdVec<CountryId, Goods>>,
    /// The share of all income that the state takes.
    pub income_tax: IdVec<CountryId, f64>,
    /// What changed the treasury since the last weekly settlement began.
    pub ledger: IdVec<CountryId, Ledger>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Nodes {
    /// `None` is an uncolonized frontier.
    pub owner: IdVec<NodeId, Option<CountryId>>,
    pub market: IdVec<NodeId, Market>,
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

/// Workers of a pop that no building hired, by what they live on. The rest have nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Livings {
    /// Paid by the state to govern.
    pub office: f64,
    pub army: f64,
    /// Paid by the people of the place.
    pub service: f64,
    /// On a plot of their own.
    pub land: f64,
}

/// At most one pop per node and profession.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pops {
    pub node: IdVec<PopId, NodeId>,
    pub profession: IdVec<PopId, ProfessionId>,
    /// People. Fractional, because births and migration move parts of a person per tick.
    pub size: IdVec<PopId, f64>,
    /// Pounds.
    pub wealth: IdVec<PopId, f64>,
    /// Pounds per worker and week, before tax.
    pub wage: IdVec<PopId, f64>,
    pub previous_wage: IdVec<PopId, f64>,
    /// Shortage (up to 1) or surplus (down to -1) of workers at the last wage adjustment.
    pub labor_scarcity: IdVec<PopId, f64>,
    /// Workers that buildings wanted last week.
    pub jobs: IdVec<PopId, f64>,
    /// Workers hired last week.
    pub employed: IdVec<PopId, f64>,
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
