//! The state on the first day: what the scenario says, and what follows from it.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use defs::{
    BudgetDef, BuildingId, BuildingTypeId, Control, CountryDef, CountryId, Defs, IdVec, IgId,
    MethodId, NodeId, PopId, ProfessionId, Rate, Rates, Scenario, TechId,
};
use rand_chacha::rand_core::SeedableRng;
use rand_chacha::ChaCha8Rng;

use super::{
    Averages, Bank, Buildings, Census, Companies, Countries, Depot, Diplomacy, Forces, Goods,
    Ledger, Links, Livings, Market, Nodes, Pops, PublicDebt, Research, Savings, Shipments,
    Standing, State, Traffic, Unpaid,
};
use crate::{economy, forces, government};

impl State {
    pub(crate) fn from_scenario(defs: &Defs, seed: u64) -> Self {
        let Scenario {
            start,
            player: _,
            countries,
            nodes,
            links,
            buildings,
            pops,
            forces: garrisons,
        } = &defs.scenario;
        let mut state = Self {
            date: *start,
            days_elapsed: 0,
            seed,
            rng: ChaCha8Rng::seed_from_u64(seed),
            log: Arc::default(),
            commands: Vec::new(),
            countries: Countries::new(
                defs,
                countries.iter().map(|c| c.treasury).collect(),
                countries
                    .iter()
                    .map(|c| c.techs.iter().copied().collect())
                    .collect(),
                countries.iter().map(|_| None).collect(),
            ),
            nodes: Nodes::new(
                defs,
                nodes
                    .iter()
                    .map(|node| match node.control {
                        Control::Country(country) => Some(country),
                        Control::Frontier => None,
                    })
                    .collect(),
            ),
            links: Links::new(links.iter().map(|l| l.level).collect()),
            shipments: Shipments::default(),
            buildings: Buildings::default(),
            pops: Pops::default(),
            forces: Forces::default(),
            diplomacy: Diplomacy::default(),
            companies: Companies::default(),
        };
        for start in buildings {
            state.buildings.add_running(
                defs,
                start.node,
                start.building,
                start.method,
                start.level,
            );
        }
        for start in pops {
            state
                .pops
                .add_settled(defs, start.node, start.profession, start.size.into());
            if start.enslaved {
                *state.pops.enslaved.iter_mut().last().expect("just added") = true;
            }
        }
        for start in garrisons {
            let Control::Country(country) = nodes[start.node].control else {
                continue;
            };
            let parts = start.parts;
            let design = state.forces.designs.saved(country, parts);
            let design = design.unwrap_or_else(|| state.forces.designs.save(country, parts));
            let force = state.forces.raise(defs, design, start.count, start.node);
            state.forces.formations.stores[force] = forces::full_stores(&state, defs, force);
        }
        state.companies = Companies::start(defs, &economy::owners_by_node(&state, defs));
        government::count_politics(&mut state, defs);
        state
    }
}

impl Countries {
    /// Every country starts with the laws and rates of the scenario, the same tariff on everything, and
    /// no debt. `active` is the one tech it may be working on. Interest groups take their
    /// stand at the first count, which needs the people of the country.
    pub(crate) fn new(
        defs: &Defs,
        treasury: IdVec<CountryId, f64>,
        techs: IdVec<CountryId, BTreeSet<TechId>>,
        active: IdVec<CountryId, Option<TechId>>,
    ) -> Self {
        let ledger = treasury.iter().copied().map(Ledger::opening).collect();
        let governance = &defs.governance;
        let countries = || defs.scenario.countries.iter();
        let budget = &defs.budget;
        let averages = treasury.iter();
        let averages = averages.map(|pounds| Averages::of_treasury(budget, *pounds));
        let groups = defs.interest_groups.iter();
        let undecided: IdVec<IgId, _> = groups.map(|_| Standing::default()).collect();
        Self {
            rates: countries().map(|def| starting_rates(budget, def)).collect(),
            automated: countries().map(|_| budget.automation.at_start).collect(),
            averages: averages.collect(),
            debt: countries().map(|_| PublicDebt::default()).collect(),
            bank: countries().map(|_| Bank::new(budget)).collect(),
            treasury,
            research: active.iter().map(|tech| research(defs, *tech)).collect(),
            laws: countries().map(|def| governance.laws_of(def)).collect(),
            standing: techs.iter().map(|_| undecided.clone()).collect(),
            techs,
            ledger,
            tariffs: starting_tariffs(defs),
        }
    }
}

impl Nodes {
    /// Markets at base prices, a normal harvest, and nothing under construction or on its way.
    pub(crate) fn new(defs: &Defs, owner: IdVec<NodeId, Option<CountryId>>) -> Self {
        let market = Market {
            price: base_prices(defs),
            previous_price: base_prices(defs),
            level: 1.0,
            supply: no_goods(defs),
            demand: no_goods(defs),
            sold: no_goods(defs),
            offers: BTreeMap::new(),
            orders: std::array::from_fn(|_| no_goods(defs)),
        };
        Self {
            market: owner.iter().map(|_| market.clone()).collect(),
            level: owner.iter().map(|_| 1.0).collect(),
            harvest: owner.iter().map(|_| 1.0).collect(),
            projects: owner.iter().map(|_| Vec::new()).collect(),
            projects_queued: 0,
            depot: owner.iter().map(|_| Depot::new()).collect(),
            berths: owner.iter().map(|_| Traffic::default()).collect(),
            colony: owner.iter().map(|_| None).collect(),
            owner,
        }
    }
}

impl Buildings {
    /// A building that has been running for a while: equipped, supplied, and solvent.
    pub(crate) fn add_running(
        &mut self,
        defs: &Defs,
        node: NodeId,
        building_type: BuildingTypeId,
        method: MethodId,
        level: u32,
    ) {
        let id = self.add_empty(defs, node, building_type, method, level);
        let (def, levels) = (&defs.methods[method], f64::from(level));
        let throughput = economy::throughput(defs, level);
        for input in &def.inputs {
            self.inputs[id][input.good] =
                input.amount * levels * throughput * defs.economy.industry.input_weeks;
        }
        for item in &def.equipment {
            self.equipment[id][item.good] = item.amount * levels;
        }
        if !def.outputs.is_empty() {
            let wage = |profession| economy::reference_wage(defs, profession);
            let weekly = economy::running_cost(defs, method, &base_prices(defs), wage);
            self.cash[id] = weekly * levels * defs.economy.industry.working_capital_weeks;
        }
    }

    /// A building with no money, goods, or equipment.
    pub(crate) fn add_empty(
        &mut self,
        defs: &Defs,
        node: NodeId,
        building_type: BuildingTypeId,
        method: MethodId,
        level: u32,
    ) -> BuildingId {
        self.node.push(node);
        self.building_type.push(building_type);
        self.method.push(method);
        self.level.push(level);
        self.cash.push(0.0);
        self.inputs.push(no_goods(defs));
        self.outputs.push(no_goods(defs));
        self.equipment.push(no_goods(defs));
        self.buffer.push(no_goods(defs));
        self.pending.push(None);
        self.last_run.push(None)
    }
}

impl Pops {
    /// A pop with its usual savings and its basic needs met.
    pub(crate) fn add_settled(
        &mut self,
        defs: &Defs,
        node: NodeId,
        profession: ProfessionId,
        size: f64,
    ) {
        let id = self.add_empty(defs, node, profession);
        let needs = &defs.professions[profession].basic_needs;
        let weekly = economy::basket_cost(needs, &base_prices(defs)) * size / 1000.0;
        self.size[id] = size;
        self.wealth[id] = weekly * defs.economy.population.savings_weeks;
        self.basic[id].fill(1.0);
        self.savings[id] = Savings::opening(self.wealth[id]);
        self.census[id] = Census::before(size);
    }

    pub(crate) fn add_empty(
        &mut self,
        defs: &Defs,
        node: NodeId,
        profession: ProfessionId,
    ) -> PopId {
        let def = &defs.professions[profession];
        let wage = economy::reference_wage(defs, profession);
        self.node.push(node);
        self.profession.push(profession);
        self.enslaved.push(false);
        self.unpaid.push(Unpaid::default());
        self.size.push(0.0);
        self.wealth.push(0.0);
        self.wage.push(wage);
        self.previous_wage.push(wage);
        self.labor_scarcity.push(0.0);
        self.jobs.push(0.0);
        self.employed.push(0.0);
        self.livings.push(Livings::default());
        self.savings.push(Savings::default());
        self.census.push(Census::default());
        self.basic.push(vec![0.0; def.basic_needs.len()]);
        self.luxury.push(vec![0.0; def.luxury_needs.len()])
    }
}

fn starting_rates(budget: &BudgetDef, country: &CountryDef) -> Rates {
    let mut rates = Rates::default();
    for rate in Rate::ALL {
        rates[rate] = budget.rates[rate].start;
    }
    for (rate, value) in &country.rates {
        rates[*rate] = *value;
    }
    rates
}

fn research(defs: &Defs, active: Option<TechId>) -> Research {
    let mut research = Research::new(defs.governance.research.starting_shares);
    if let Some(tech) = active {
        research.active[defs.techs[tech].branch as usize] = active;
    }
    research
}

pub(crate) fn no_goods(defs: &Defs) -> Goods {
    defs.goods.iter().map(|_| 0.0).collect()
}

pub(crate) fn starting_tariffs(defs: &Defs) -> IdVec<CountryId, IdVec<CountryId, Goods>> {
    let rate = defs.economy.freight.starting_tariff;
    let on_every_good: Goods = defs.goods.iter().map(|_| rate).collect();
    let countries = &defs.scenario.countries;
    let on_everyone: IdVec<CountryId, Goods> =
        countries.iter().map(|_| on_every_good.clone()).collect();
    countries.iter().map(|_| on_everyone.clone()).collect()
}

fn base_prices(defs: &Defs) -> Goods {
    defs.goods.iter().map(|good| good.base_price).collect()
}
