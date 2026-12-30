//! The list of everything that there is to measure in a world.

use defs::{CountryId, GoodId, LinkId, Livelihood, Measure, NodeId, PopId, Posting, TechBranch};
use sim::Overview;

/// What there is to measure in this world. A full-size one has a million measures, so the common
/// ones are listed kind by kind, which leaves little to sort.
pub(crate) fn all(world: &Overview) -> Vec<Measure> {
    let (state, defs) = (world.state(), world.defs());
    let mut all = Vec::new();
    let nodes = || state.nodes.owner.ids();
    let of_markets: [fn(NodeId, GoodId) -> Measure; 6] = [
        Measure::Price,
        Measure::PriceOverNormal,
        Measure::Supply,
        Measure::Demand,
        Measure::Stock,
        Measure::NetFlow,
    ];
    for kind in of_markets {
        all.extend(nodes().flat_map(|node| defs.goods.ids().map(move |good| kind(node, good))));
    }
    let buildings = || state.buildings.node.ids();
    all.extend(buildings().map(Measure::BuildingLevel));
    all.extend(buildings().flat_map(|building| {
        let method = &defs.methods[state.buildings.method[building]];
        let made = method.outputs.iter();
        made.map(move |output| Measure::Output(building, output.good))
    }));
    for kind in [Measure::Workers, Measure::EquipmentCondition] {
        all.extend(buildings().map(kind));
    }
    let projects = || state.nodes.projects.iter().flatten();
    for kind in [Measure::Progress, Measure::Materials] {
        all.extend(projects().map(|project| kind(project.id)));
    }
    let of_links: [fn(LinkId) -> Measure; 6] = [
        Measure::LinkLevel,
        Measure::LinkCapacity,
        Measure::LinkLoad,
        Measure::FreightCost,
        Measure::CongestionSurcharge,
        Measure::TransitDays,
    ];
    for kind in of_links {
        all.extend(state.links.level.ids().map(kind));
    }
    let of_pops: [fn(PopId) -> Measure; 6] = [
        Measure::PopSize,
        Measure::Wealth,
        Measure::StandardOfLiving,
        Measure::Wage,
        Measure::Unemployment,
        Measure::RealWage,
    ];
    for kind in of_pops {
        all.extend(state.pops.node.ids().map(kind));
    }
    let enslaved = state
        .pops
        .node
        .ids()
        .filter(|pop| state.pops.enslaved[*pop]);
    all.extend(enslaved.map(Measure::UnpaidWork));
    let free = state
        .pops
        .node
        .ids()
        .filter(|pop| !state.pops.enslaved[*pop]);
    for pop in free {
        let profession = state.pops.profession[pop];
        let groups = defs.interest_groups.ids().filter(|group| {
            let mut support = defs.interest_groups[*group].support.iter();
            support.any(|support| support.profession == profession)
        });
        all.extend(groups.map(|group| Measure::Support(pop, group)));
    }
    all.extend(nodes().map(Measure::NodeStandardOfLiving));
    for country in state.countries.treasury.ids() {
        national(world, country, &mut all);
    }
    tariffs(world, &mut all);
    crate::figures_budget::measures(world, &mut all);
    crate::figures_companies::measures(world, &mut all);
    crate::figures_forces::measures(world, &mut all);
    crate::figures_diplomacy::measures(world, &mut all);
    crate::figures_crises::measures(world, &mut all);
    all
}

fn national(world: &Overview, country: CountryId, all: &mut Vec<Measure>) {
    all.extend([
        Measure::Population(country),
        Measure::AverageStandardOfLiving(country),
        Measure::NationalUnemployment(country),
        Measure::PriceIndex(country),
        Measure::NationalFreightLoad(country),
        Measure::Treasury(country),
        Measure::WeekNet(country),
        Measure::YearNet(country),
        Measure::Unrest(country),
        Measure::ResearchPoints(country),
        Measure::Bureaucracy(country),
    ]);
    for living in Livelihood::ALL {
        all.push(Measure::LivingBy(country, living));
    }
    for branch in TechBranch::ALL {
        all.push(Measure::BranchPoints(country, branch));
    }
    for tech in world.defs().techs.ids() {
        all.push(Measure::TechProgress(country, tech));
    }
    for group in world.defs().interest_groups.ids() {
        all.extend([
            Measure::Clout(country, group),
            Measure::Approval(country, group),
            Measure::GroupRealWage(country, group),
            Measure::GroupLiving(country, group),
        ]);
    }
    for good in world.defs().goods.ids() {
        all.push(Measure::AverageTariff(country, good));
    }
    for posting in Posting::ALL {
        all.extend([
            Measure::WeekPosted(country, posting),
            Measure::YearPosted(country, posting),
        ]);
    }
}

fn tariffs(world: &Overview, all: &mut Vec<Measure>) {
    let countries = || world.state().countries.treasury.ids();
    for importer in countries() {
        for partner in countries().filter(|partner| *partner != importer) {
            let goods = world.defs().goods.ids();
            all.extend(goods.map(|good| Measure::TariffRate {
                importer,
                partner,
                good,
            }));
        }
    }
}
