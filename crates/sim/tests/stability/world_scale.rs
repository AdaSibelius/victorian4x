//! A world of the size that Phase 2 aims for: trade reaches across it, keeps to its links, and
//! repeats exactly.

#[path = "../common/world_scale.rs"]
mod generator;

use std::collections::BTreeSet;
use std::sync::{Arc, LazyLock};

use defs::{CountryId, Defs, IdVec, LinkId, NodeId, WorldCommand};
use sim::{CommandLog, State, World};

const SEED: u64 = 42;
const WEEKS: u64 = 6;

static EARTH_SIZED: LazyLock<Arc<Defs>> = LazyLock::new(|| Arc::new(generator::world_scale_defs()));

/// Every week another country widens the fullest of its links that it may.
fn widen(world: &mut World) {
    let week = world.state().days_elapsed / 7;
    let country = CountryId((week % 50) as u16);
    let state = world.state();
    let mut works = Vec::new();
    for link in state.links.level.ids() {
        let def = &world.defs().scenario.links[link];
        let ours = |node: &NodeId| state.nodes.owner[*node] == Some(country);
        if let Some(node) = [def.from, def.to].into_iter().find(ours) {
            works.push((state.links.traffic[link].this_week(), link, node));
        }
    }
    works.sort_by(|a, b| b.0.total_cmp(&a.0));
    let widened = works.into_iter().any(|(_, link, node)| {
        let order = WorldCommand::UpgradeLink {
            country,
            node,
            link,
        };
        world.submit(order).is_ok()
    });
    assert!(widened, "{country:?} has no link to widen");
}

fn run(world: &mut World, weeks: u64) {
    for _ in 0..weeks {
        widen(world);
        for _ in 0..7 {
            world.tick_day();
        }
    }
}

/// Space on the later links of a way is booked weeks ahead, and a link may be in worse repair by then.
/// So `most` keeps the largest capacity that each link has had.
fn check_links(world: &World, most: &mut IdVec<LinkId, f64>) {
    for (link, most) in most.ids().zip(&mut **most) {
        let tons = world.state().links.traffic[link].this_week();
        *most = most.max(world.explain_link_capacity(link, None));
        assert!(tons <= *most + 1e-6, "{link:?}: {tons} of {most}");
    }
}

/// What left today goes from one end of a link to the next, and never comes back to a node.
/// Returns how many shipments there were, and the most links that one takes.
fn check_routes(defs: &Defs, state: &State) -> (usize, usize) {
    let (mut sent, mut longest) = (0, 0);
    let today = state.shipments.iter();
    for shipment in today.filter(|shipment| shipment.departed == state.days_elapsed) {
        let mut at = shipment.from;
        let mut visited = BTreeSet::from([at]);
        for leg in &shipment.legs {
            let link = &defs.scenario.links[leg.link];
            assert!([link.from, link.to].contains(&at), "{shipment:?}");
            at = if link.from == at { link.to } else { link.from };
            assert!(visited.insert(at), "it goes in circles: {shipment:?}");
        }
        assert_eq!(at, shipment.to);
        sent += 1;
        longest = longest.max(shipment.legs.len());
    }
    (sent, longest)
}

#[test]
fn goods_cross_the_whole_world_and_keep_to_its_links() {
    let nodes = EARTH_SIZED.scenario.nodes.len();
    let links = EARTH_SIZED.scenario.links.len();
    assert_eq!((nodes, links), (generator::NODES, generator::LINKS));
    let mut world = World::new(Arc::clone(&EARTH_SIZED), SEED);
    let mut most: IdVec<LinkId, f64> = world.state().links.level.iter().map(|_| 0.0).collect();
    for week in 1..=WEEKS {
        run(&mut world, 1);
        check_links(&world, &mut most);
        let (sent, longest) = check_routes(&EARTH_SIZED, world.state());
        assert!(sent > 10_000, "week {week}: only {sent} shipments");
        assert!(longest > 10, "week {week}: no way has over {longest} links");
    }
}

#[test]
fn a_save_and_the_command_log_lead_to_the_same_world() {
    let defs = Arc::clone(&EARTH_SIZED);
    let mut world = World::new(Arc::clone(&defs), SEED);
    run(&mut world, WEEKS / 2);
    let mut resumed = World::load(&world.save()).expect("a fresh save loads");
    for world in [&mut world, &mut resumed] {
        run(world, WEEKS / 2);
    }
    let end = world.state_hash();
    assert_eq!(resumed.state_hash(), end, "the save diverged");
    assert_eq!(world.state().commands.len() as u64, WEEKS);

    let log = CommandLog::from_bytes(&world.command_log().to_bytes());
    let log = log.expect("a fresh log is readable");
    let replayed = log.replay(defs).expect("the log fits its scenario");
    assert_eq!(replayed.state_hash(), end, "the replay diverged");
}
