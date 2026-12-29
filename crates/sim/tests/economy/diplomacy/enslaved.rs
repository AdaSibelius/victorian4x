//! Enslaved people are never called to arms (ADR-059).

use super::*;

// Positions in governance.ron.
const SLAVERY: defs::LawId = defs::LawId(10);

#[test]
fn enslaved_people_join_neither_the_militia_nor_an_army() {
    // As many in London as free laborers, and twice as many at Wigan.
    let mut world = theater(|defs| {
        for country in [BRITAIN, FRANCE] {
            defs.scenario.countries[country].laws = vec![SLAVERY];
        }
        for (node, size) in [(LONDON, 20_000), (WIGAN, 50_000)] {
            defs.scenario.pops.push(StartPop {
                node,
                profession: LABORERS,
                size,
                enslaved: true,
            });
        }
        let rules = &mut defs.economy.population;
        rules.births_per_year = 0.0;
        rules.deaths_per_year = 0.0;
        rules.hunger_deaths_per_year = 0.0;
        rules.migration_per_month = 0.0;
        defs.livelihoods.retraining.share_per_month = 0.0;
        defs.livelihoods.emigration.share_per_month = 0.0;
    });
    let army = raise(&mut world, BRITAIN, ARMY, 10);
    run(&mut world, 60);
    war_for(&mut world, &[Demand::Cession(WIGAN)]);
    let front = front_at(&world, WIGAN);
    let ends = world.state().diplomacy.fronts[front].ends;
    let side = usize::from(ends[1] == WIGAN);
    // Only the 25,000 free laborers of Wigan defend it.
    let militia = world.explain_defense(front, side, None);
    assert_close(militia, 0.05 * 25.0);

    order(&mut world, assign(BRITAIN, army, Mission::Front(front)));
    run(&mut world, 5);
    let strength = |world: &World| world.state().forces.formations.strength[army];
    let weakened = strength(&world);
    assert!(weakened < 1.0);
    let people = |world: &World, enslaved: bool| -> f64 {
        let pops = &world.state().pops;
        let all = pops.node.ids().filter(|pop| pops.node[*pop] == LONDON);
        let held = all.filter(|pop| pops.enslaved[*pop] == enslaved);
        held.map(|pop| pops.size[pop]).sum()
    };
    let before = [false, true].map(|enslaved| people(&world, enslaved));
    // It never left London, and rests there.
    let rest = WorldCommand::SetMission {
        country: BRITAIN,
        formation: army,
        mission: None,
    };
    order(&mut world, rest);
    run(&mut world, 30);
    assert!(strength(&world) > weakened);
    assert!(people(&world, false) < before[0]);
    assert_close(people(&world, true), before[1]);
}
