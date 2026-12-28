//! A campaign whose governments have been busy.

use defs::{Amount, BuildingTypeId, GoodId, LawId, MethodId, NodeId, StartBuilding, WorldCommand};
use sim::World;

use crate::campaign::{research, DRILL, FRANCE, HOT_BLAST, PUDDLING};
use crate::common::{fixture_defs, run, BRITAIN};

/// 45 days in which Britain closed its ports, put most of its research into the military, and
/// began to colonize the Cape. Its new mines are ports, and the one at the Cape digs up the
/// coal that the colony needs. France studies puddling.
pub fn reforming_campaign() -> World {
    let mut defs = (*fixture_defs()).clone();
    let (london, cape) = (NodeId(0), NodeId(3));
    for node in [london, cape] {
        defs.scenario.buildings.push(StartBuilding {
            node,
            building: BuildingTypeId(0),
            method: MethodId(0),
            level: 1,
        });
    }
    defs.governance.colonization.supplies = vec![Amount {
        good: GoodId(1),
        amount: 4.0,
    }];
    let mut world = World::new(defs.into(), 42);
    let country = BRITAIN;
    let commands = [
        WorldCommand::EnactLaw {
            country,
            law: LawId(1),
        },
        WorldCommand::SetResearchShares {
            country,
            industry: 200,
            society: 200,
            military: 600,
        },
        research(BRITAIN, HOT_BLAST),
        research(BRITAIN, DRILL),
        research(FRANCE, PUDDLING),
        WorldCommand::ClaimFrontier {
            country,
            node: cape,
        },
    ];
    for command in commands {
        assert_eq!(world.submit(command), Ok(()));
    }
    run(&mut world, 45);
    world
}
