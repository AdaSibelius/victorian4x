//! Turns a world into what the UI reads. Never changes the world.

use std::sync::Arc;

use defs::{
    BuildingRow, DesignRow, Figures, FormationRow, History, MarketRow, PopRow, ProjectRow,
    ResearchRow, Snapshot, TickSpeed, VoyageRow, YardOrderRow,
};
use sim::World;

use crate::{companies, figures, standing};

/// Remembers the weeks it has seen. History is not saved with a campaign.
#[derive(Default)]
pub struct Projector {
    history: Arc<History>,
    /// The figures of today, if the history needed them already.
    today: Option<(u64, Arc<Figures>)>,
}

impl Projector {
    /// Call after every day. On the last day of a week, its ledgers are complete and it joins the
    /// history.
    pub fn day_passed(&mut self, world: &World) {
        let state = world.state();
        self.today = None;
        if state.days_elapsed % 7 != 6 {
            return;
        }
        let figures = Arc::new(figures::all(world, &self.history));
        let history = self.history.with_week(week_of(world), state.date, &figures);
        self.history = Arc::new(history);
        self.today = Some((state.days_elapsed, figures));
    }

    /// Orders given since change nothing before the next day.
    fn figures(&self, world: &World) -> Arc<Figures> {
        let today = world.state().days_elapsed;
        match &self.today {
            Some((day, figures)) if *day == today => Arc::clone(figures),
            _ => Arc::new(figures::all(world, &self.history)),
        }
    }

    /// `speed` belongs to whoever drives the world, and `refusal` is why it refused the driver's
    /// latest command.
    pub fn snapshot(&self, world: &World, speed: TickSpeed, refusal: Option<String>) -> Snapshot {
        let (state, defs) = (world.state(), world.defs());
        let waiting = state.commands.iter().rev();
        let waiting = waiting.take_while(|logged| logged.day > state.days_elapsed);
        let mut waiting: Vec<_> = waiting.map(|logged| logged.command).collect();
        waiting.reverse();

        let mut markets = Vec::new();
        let mut projects = Vec::new();
        for node in state.nodes.owner.ids() {
            markets.extend(defs.goods.ids().map(|good| MarketRow {
                node,
                good,
                top_supplier: world.top_supplier(node, good),
            }));
            let queue = (0..).zip(&state.nodes.projects[node]);
            projects.extend(queue.map(|(place, project)| ProjectRow {
                id: project.id,
                node,
                work: project.work,
                place,
                is_private: project.purse.is_some(),
                company: state.companies.projects.get(&project.id).copied(),
            }));
        }
        let unlocked_components = state
            .countries
            .techs
            .iter()
            .map(|known| {
                defs.components
                    .ids()
                    .filter(|id| {
                        defs.components[*id]
                            .unlocked_by
                            .is_none_or(|tech| known.contains(&tech))
                    })
                    .collect()
            })
            .collect();
        let designs = state
            .forces
            .designs
            .country
            .ids()
            .map(|id| DesignRow {
                country: state.forces.designs.country[id],
                parts: state.forces.designs.parts[id],
            })
            .collect();
        let mut yard_orders = Vec::new();
        for (&building, queue) in &state.forces.yards {
            let node = state.buildings.node[building];
            for (place, order) in (0..).zip(queue) {
                yard_orders.push(YardOrderRow {
                    id: order.id,
                    building,
                    node,
                    design: order.design,
                    count: order.count,
                    place,
                });
            }
        }
        let forces = &state.forces.formations;
        let formations = forces
            .node
            .ids()
            .map(|id| FormationRow {
                country: forces.country[id],
                design: forces.design[id],
                count: forces.count[id],
                node: forces.node[id],
                voyage: forces.voyage[id].map(|v| VoyageRow {
                    to: v.to,
                    arrives: v.arrives,
                }),
                mission: forces.mission[id],
            })
            .collect();
        let (buildings, pops) = (&state.buildings, &state.pops);
        Snapshot {
            date: state.date,
            days_elapsed: state.days_elapsed,
            speed,
            log: Arc::clone(&state.log),
            waiting,
            refusal,
            figures: self.figures(world),
            history: Arc::clone(&self.history),
            owners: state.nodes.owner.clone(),
            techs: state.countries.techs.clone(),
            unlocked_components,
            laws: state.countries.laws.clone(),
            automated: state.countries.automated.clone(),
            lenders: state
                .countries
                .debt
                .iter()
                .map(|debt| debt.loans.keys().copied().collect())
                .collect(),
            research: state
                .countries
                .research
                .iter()
                .map(|r| ResearchRow {
                    active: r.active,
                    shares: r.shares,
                    spare: r.spare,
                })
                .collect(),
            markets,
            buildings: buildings
                .node
                .ids()
                .map(|id| BuildingRow {
                    node: buildings.node[id],
                    building_type: buildings.building_type[id],
                    method: buildings.method[id],
                    pending: buildings.pending[id],
                    company: state.companies.sites.get(&id).map(|site| site.company),
                })
                .collect(),
            projects,
            links: companies::links(world),
            companies: companies::rows(world),
            pops: pops
                .node
                .ids()
                .map(|id| PopRow {
                    node: pops.node[id],
                    profession: pops.profession[id],
                    enslaved: pops.enslaved[id],
                })
                .collect(),
            designs,
            yard_orders,
            formations,
            treaties: standing::treaties(world),
            wars: standing::wars(world),
            fronts: standing::fronts(world),
            occupied: state.diplomacy.occupied.clone(),
            partitions: state.diplomacy.partitions.clone(),
            naval_races: state
                .diplomacy
                .naval_races
                .iter()
                .map(|(a, b)| [*a, *b])
                .collect(),
            great_powers: world.great_powers(),
            colonies: standing::colonies(world),
        }
    }
}

/// Weeks since the campaign began. A week begins with the settlement that opens its ledgers.
pub(crate) fn week_of(world: &World) -> u64 {
    world.state().days_elapsed / 7
}
