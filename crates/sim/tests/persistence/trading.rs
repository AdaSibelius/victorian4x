//! A campaign with freight under way.

use defs::{Amount, Control, GoodId, LinkId, LinkModeId, LinkPriority, NodeId, WorldCommand};
use sim::World;

use crate::campaign::FRANCE;
use crate::common::{fixture_defs, run, BRITAIN};

/// 20 days in which French London buys British coal: one shipment has arrived, another is on
/// its way, and tariffs, a link priority, and a link upgrade have been ordered.
pub fn trading_campaign() -> World {
    let coal = GoodId(1);
    let mut defs = (*fixture_defs()).clone();
    defs.scenario.nodes[NodeId(0)].control = Control::Country(FRANCE);
    defs.professions[defs.scenario.pops[0].profession].basic_needs = vec![Amount {
        good: coal,
        amount: 1.0,
    }];
    defs.link_modes[LinkModeId(0)].cost_per_ton_km = 0.001;
    let mut world = World::new(defs.into(), 42);
    let link = LinkId(0);
    let commands = [
        WorldCommand::SetTariff {
            country: FRANCE,
            partner: BRITAIN,
            good: coal,
            permille: 250,
        },
        WorldCommand::SetLinkPriority {
            country: FRANCE,
            link,
            priority: LinkPriority::Materials,
        },
        WorldCommand::UpgradeLink {
            country: BRITAIN,
            node: NodeId(1),
            link,
        },
    ];
    for command in commands {
        assert_eq!(world.submit(command), Ok(()));
    }
    run(&mut world, 20);
    world
}
