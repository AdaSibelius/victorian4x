//! Who may open new places of an industry once a company has a charter for it.

use defs::{Control, WorldCommand};

use super::*;

const CAPE: NodeId = NodeId(3);
/// Founded after the miners of Wigan.
const RIVALS: CompanyId = CompanyId(3);

/// A third place where coal is wanted, with people who could own a mine.
fn settle_the_cape(defs: &mut Defs) {
    defs.scenario.nodes[CAPE].control = Control::Country(BRITAIN);
    defs.scenario.pops.push(StartPop {
        node: CAPE,
        profession: CLERKS,
        size: 1000,
        enslaved: false,
    });
}

fn grant(world: &mut World, company: CompanyId) {
    let country = BRITAIN;
    let order = WorldCommand::GrantCharter { country, company };
    assert_eq!(world.submit(order), Ok(()));
}

/// The most that `count` finds in a bit more than a year. Places that do not pay close again.
fn most(world: &mut World, count: impl Fn(&World) -> usize) -> usize {
    let after_each_week = (0..60).map(|_| {
        weeks(world, 1);
        count(world)
    });
    after_each_week.max().expect("there are weeks")
}

#[test]
fn owners_open_no_new_places_of_a_chartered_industry() {
    let mut open = mining(|defs| {
        // Companies stay as they are, and owners build what they can.
        defs.companies.growth.payback_weeks = 0.0;
        let owners = &mut defs.livelihoods.owners;
        (owners.investment_share, owners.projects) = (0.9, 1);
        settle_the_cape(defs);
    });
    until(&mut open, 20, is_founded);
    // One that they began before the charter is still finished.
    let begun = open.state().nodes.projects[LONDON].len();
    assert_eq!(begun, 1);
    let mut chartered = open.clone();
    grant(&mut chartered, MINERS);
    let mines = |world: &World| world.state().buildings.level.len();
    assert_eq!(
        [most(&mut open, mines), most(&mut chartered, mines)],
        [3, 2]
    );
}

#[test]
fn a_company_opens_no_new_places_while_a_rival_has_the_charter() {
    let mut open = mining(|defs| {
        defs.companies.founding.rivals = 2;
        another_mine(defs);
        settle_the_cape(defs);
    });
    let is_there = |world: &World| world.state().companies.home.len() > RIVALS.0 as usize;
    until(&mut open, 20, is_there);
    let mut chartered = open.clone();
    grant(&mut chartered, RIVALS);
    let ours = |world: &World| sites(world).len();
    assert_eq!([most(&mut open, ours), most(&mut chartered, ours)], [2, 1]);
}
