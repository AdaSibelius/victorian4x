//! Cancelling and reordering construction.

use defs::{ProjectId, Work, WorldCommand};
use sim::{CommandRejection, World};

use crate::common::{run, BRITAIN};
use crate::setup::*;

fn cancel(project: ProjectId) -> WorldCommand {
    WorldCommand::CancelProject {
        country: BRITAIN,
        project,
    }
}

fn move_to(project: ProjectId, place: u32) -> WorldCommand {
    WorldCommand::MoveProject {
        country: BRITAIN,
        project,
        place,
    }
}

fn queue(world: &World) -> Vec<ProjectId> {
    let queue = &world.state().nodes.projects[WIGAN];
    queue.iter().map(|project| project.id).collect()
}

fn submit(world: &mut World, command: WorldCommand) {
    assert_eq!(world.submit(command), Ok(()), "{command:?}");
}

/// A mine, a mine, and a road, waiting at Wigan in this order.
fn three_projects() -> (World, [ProjectId; 3]) {
    let mut world = world(staff_the_ironworks);
    submit(&mut world, build(WIGAN, COAL_MINE));
    submit(&mut world, build(WIGAN, COAL_MINE));
    let (country, node, link) = (BRITAIN, WIGAN, ROAD);
    let upgrade = WorldCommand::UpgradeLink {
        country,
        node,
        link,
    };
    submit(&mut world, upgrade);
    run(&mut world, 1);
    let ids = queue(&world).try_into().expect("three projects wait");
    (world, ids)
}

#[test]
fn a_cancelled_project_leaves_the_queue_and_its_goods_are_scrapped() {
    let (mut world, [first, second, road]) = three_projects();
    // The first market on day 7 delivers the iron. The next one is on day 14.
    run(&mut world, 11);
    let site = &world.state().nodes.projects[WIGAN][0];
    assert_eq!((site.id, site.delivered[IRON]), (first, 10.0));
    submit(&mut world, cancel(first));
    run(&mut world, 1);
    assert_eq!(queue(&world), [second, road]);
    let next = &world.state().nodes.projects[WIGAN][0];
    assert_eq!((next.delivered[IRON], next.days_worked), (0.0, 0));
    // The mine never got its level, and the queue goes on.
    assert_eq!(world.state().buildings.level[WIGAN_MINE], 4);
    run(&mut world, 1);
    assert!(world.state().nodes.projects[WIGAN][0].delivered[IRON] > 0.0);
}

#[test]
fn a_moved_project_keeps_its_goods_and_its_progress() {
    let (mut world, [first, second, road]) = three_projects();
    run(&mut world, 20);
    let before = world.state().nodes.projects[WIGAN][0].clone();
    assert!(before.days_worked > 0);
    submit(&mut world, move_to(road, 0));
    run(&mut world, 1);
    assert_eq!(queue(&world), [road, first, second]);
    let queue_now = &world.state().nodes.projects[WIGAN];
    assert_eq!(queue_now[0].work, Work::Link(ROAD));
    assert_eq!(queue_now[1], before);
    // Past the end means last.
    submit(&mut world, move_to(road, 99));
    run(&mut world, 1);
    assert_eq!(queue(&world), [first, second, road]);
    assert_eq!(
        world.state().nodes.projects[WIGAN][0].days_worked,
        before.days_worked + 1
    );
}

#[test]
fn a_project_is_known_by_its_number_after_those_before_it_are_gone() {
    let (mut world, [first, second, road]) = three_projects();
    // On one day: the second command still means the same project, and repeating it is harmless.
    submit(&mut world, cancel(first));
    submit(&mut world, cancel(second));
    submit(&mut world, cancel(second));
    submit(&mut world, move_to(second, 0));
    run(&mut world, 1);
    assert_eq!(queue(&world), [road]);
    submit(&mut world, build(WIGAN, COAL_MINE));
    run(&mut world, 1);
    let new = queue(&world)[1];
    assert!(
        ![first, second, road].contains(&new),
        "{new:?} is used twice"
    );
}

#[test]
fn only_the_owner_of_a_queue_can_change_it() {
    let (mut world, [first, _, _]) = three_projects();
    let before = world.state_hash();
    let country = defs::CountryId(1);
    let cases = [
        (
            WorldCommand::CancelProject {
                country,
                project: first,
            },
            CommandRejection::NotInControl,
        ),
        (
            WorldCommand::MoveProject {
                country,
                project: first,
                place: 1,
            },
            CommandRejection::NotInControl,
        ),
        (cancel(ProjectId(9)), CommandRejection::UnknownProject),
        (move_to(ProjectId(9), 0), CommandRejection::UnknownProject),
    ];
    for (command, rejection) in cases {
        assert_eq!(world.submit(command), Err(rejection), "{command:?}");
    }
    assert_eq!(world.state_hash(), before);
}
