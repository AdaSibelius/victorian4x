//! Governments, observed through a running world: laws, politics, research, and colonies.

mod colonies;
mod explain;
mod laws;
mod politics;
mod reforms;
mod research;

use defs::{CountryId, Defs, IgId, LawId, NodeId, TechId, WorldCommand};
use sim::World;

use crate::common::BRITAIN;

const FRANCE: CountryId = CountryId(1);
const WORKINGMEN: IgId = IgId(0);
const CAPE: NodeId = NodeId(3);
const HOT_BLAST: TechId = TechId(0);
const PUDDLING: TechId = TechId(1);
const DRILL: TechId = TechId(2);

// Positions in governance.ron.
const OPEN_PORTS: LawId = LawId(0);
const CLOSED_PORTS: LawId = LawId(1);
const LOW_TAX: LawId = LawId(3);
const HOME_RULE: LawId = LawId(5);
const OWN_LAND: LawId = LawId(6);
const SERFDOM: LawId = LawId(8);
const FREE_LABOR: LawId = LawId(9);
const SLAVERY: LawId = LawId(10);
const PARTNERS: LawId = LawId(11);
const HALF_STATE: LawId = LawId(14);

fn order(world: &mut World, command: WorldCommand) {
    assert_eq!(world.submit(command), Ok(()), "{command:?}");
}

fn enact(world: &mut World, law: LawId) {
    let country = BRITAIN;
    order(world, WorldCommand::EnactLaw { country, law });
}

/// Nobody is born, dies, or moves, so that numbers per person stay what they were.
fn freeze_population(defs: &mut Defs) {
    let rules = &mut defs.economy.population;
    rules.births_per_year = 0.0;
    rules.deaths_per_year = 0.0;
    rules.hunger_deaths_per_year = 0.0;
    rules.migration_per_month = 0.0;
}
