//! The small test campaign shared by these tests: `crates/defs/tests/fixtures/valid`.

use std::path::Path;
use std::sync::Arc;

use defs::{load_defs, CountryId, Defs, TechId, WorldCommand};
use sim::World;

pub const BRITAIN: CountryId = CountryId(0);
pub const FRANCE: CountryId = CountryId(1);
/// Requires puddling, which only Britain knows at the start.
pub const HOT_BLAST: TechId = TechId(0);
pub const PUDDLING: TechId = TechId(1);
pub const DRILL: TechId = TechId(2);

pub fn fixture_defs() -> Arc<Defs> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../defs/tests/fixtures/valid");
    Arc::new(load_defs(&dir).expect("the fixture is valid"))
}

pub fn research(country: CountryId, tech: TechId) -> WorldCommand {
    WorldCommand::SetResearch { country, tech }
}

pub fn run(world: &mut World, days: u32) {
    for _ in 0..days {
        world.tick_day();
    }
}

/// 400 days with commands on the first day, twice on one day, and one still waiting at the end.
pub fn campaign(defs: Arc<Defs>, seed: u64) -> World {
    let mut world = World::new(defs, seed);
    let submit = |world: &mut World, country, tech| {
        let accepted = world.submit(research(country, tech));
        assert_eq!(accepted, Ok(()));
    };
    submit(&mut world, BRITAIN, HOT_BLAST);
    run(&mut world, 100);
    submit(&mut world, FRANCE, DRILL);
    submit(&mut world, FRANCE, PUDDLING);
    run(&mut world, 300);
    submit(&mut world, BRITAIN, DRILL);
    world
}
