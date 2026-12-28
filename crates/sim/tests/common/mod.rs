//! The small test campaign shared by these tests: `crates/defs/tests/fixtures/valid`.

use std::path::Path;
use std::sync::Arc;

use defs::{load_defs, CountryId, Defs};
use sim::World;

pub const BRITAIN: CountryId = CountryId(0);

pub fn fixture_defs() -> Arc<Defs> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../defs/tests/fixtures/valid");
    Arc::new(load_defs(&dir).expect("the fixture is valid"))
}

pub fn run(world: &mut World, days: u32) {
    for _ in 0..days {
        world.tick_day();
    }
}
