//! Who runs links, what they earn, and what happens to a link without supplies.

use defs::{CarriedMode, Cause, Control, Corporate, LinkModeId, TechId};

use super::*;
use crate::explain::assert_explained;

const CARRIER: CompanyId = CompanyId(0);
const LANE: defs::LinkId = defs::LinkId(1);
const ROAD_MODE: LinkModeId = LinkModeId(0);
const HOT_BLAST: TechId = TechId(0);
const PUDDLING: TechId = TechId(1);

/// Coal goes down the road to London at 1 pound a unit, and companies run roads. They use up so
/// much iron for a million tons moved a kilometer.
fn roads(iron: f64, change: impl FnOnce(&mut Defs)) -> World {
    coal_for_london(1.0, |defs| {
        defs.companies.carriers.modes = vec![CarriedMode {
            mode: ROAD_MODE,
            supplies: vec![amount(IRON, iron)],
            widened_with: None,
        }];
        change(defs);
    })
}

#[test]
fn a_carrier_keeps_a_fifth_of_the_fares_and_its_crews_get_the_rest() {
    let mut world = roads(0.0, |_| {});
    let before = money(world.state());
    weeks(&mut world, 1);
    let state = world.state();
    let sent: f64 = state.shipments.iter().map(|sent| sent.amount()).sum();
    assert!(sent > 0.0);
    // 1 pound for each unit, of which the fixture leaves crews 80%.
    assert_explained(0.2 * sent, |out| world.explain_link_earnings(ROAD, out));
    assert_explained(0.2 * sent, |out| world.explain_company_profit(CARRIER, out));
    let freight: f64 = state.pops.savings.iter().map(|s| s.freight).sum();
    assert_close(freight, 0.8 * sent);
    assert_close(money(state), before);
}

#[test]
fn the_carriers_of_both_countries_share_a_link_between_them() {
    let world = roads(0.0, |defs| {
        defs.companies.carriers.modes[0].mode = LinkModeId(1)
    });
    let french = CompanyId(1);
    assert_eq!(world.carriers(LANE), [Some(CARRIER), Some(french)]);
    // The cape belongs to nobody, so the British run the whole lane to it.
    let cape = defs::LinkId(2);
    assert_eq!(world.carriers(cape), [Some(CARRIER), Some(CARRIER)]);
    assert_eq!(world.carriers(ROAD), [None, None], "roads have no company");
    // Nor does a lane between two places that nobody rules.
    let world = roads(0.0, |defs| {
        defs.companies.carriers.modes[0].mode = LinkModeId(1);
        defs.scenario.nodes[LONDON].control = Control::Frontier;
        defs.scenario.countries[BRITAIN].capital = WIGAN;
        defs.scenario.nodes[NodeId(2)].control = Control::Country(FRANCE);
    });
    assert_eq!(world.carriers(cape), [None, None]);
}

#[test]
fn a_link_without_supplies_wears_down_to_half_of_its_capacity() {
    // Nobody makes iron.
    let mut world = roads(1000.0, |defs| defs.economy.population.savings_weeks = 1e6);
    let new = world.explain_link_capacity(ROAD, None);
    let mut last = 1.0;
    for _ in 0..30 {
        weeks(&mut world, 1);
        let condition = world.explain_link_condition(ROAD, None);
        assert!(condition <= last + 1e-9 && condition >= 0.5);
        last = condition;
    }
    assert!(last < 0.51, "{last}");
    assert_explained(last, |out| world.explain_link_condition(ROAD, out));
    assert_explained(last * new, |out| world.explain_link_capacity(ROAD, out));
    let mut terms = Vec::new();
    world.explain_link_condition(ROAD, Some(&mut terms));
    assert!(terms
        .iter()
        .any(|term| term.cause == Cause::Corporate(Corporate::LackOf(IRON))));
}

/// A road with too little room, which carriers may widen once their country has a technology.
fn full_road(widened_with: Option<TechId>) -> World {
    roads(0.0, |defs| {
        defs.companies.carriers.modes[0].widened_with = widened_with;
        // Two levels have room for 20 units of coal at 2 tons each, and London burns 40.
        defs.link_modes[ROAD_MODE].capacity_per_level = 20.0;
        defs.livelihoods.building.crew = 10;
        defs.livelihoods.building.professions = vec![LABORERS];
        // Owners do not dig, so London needs somebody who does.
        defs.scenario.pops.push(StartPop {
            node: LONDON,
            profession: LABORERS,
            size: 1000,
            enslaved: false,
        });
    })
}

#[test]
fn a_carrier_widens_a_full_link_with_its_own_money() {
    // Britain knows how to puddle iron.
    let mut world = full_road(Some(PUDDLING));
    let treasury = world.state().countries.treasury[BRITAIN];
    until(&mut world, 200, |world| {
        world.state().links.level[ROAD] == 3
    });
    let state = world.state();
    assert_eq!(state.commands.len(), 0);
    assert!(state.countries.treasury[BRITAIN] >= treasury);
    run(&mut world, 7);
    assert_explained(world.state().companies.cash[CARRIER], |out| {
        world.explain_company_cash(CARRIER, out)
    });
}

#[test]
fn a_carrier_leaves_a_full_link_as_it_is_without_the_technology_to_widen_it() {
    let mut world = full_road(Some(HOT_BLAST));
    weeks(&mut world, 200);
    let state = world.state();
    assert!(!state.countries.techs[BRITAIN].contains(&HOT_BLAST));
    assert_eq!(state.links.level[ROAD], 2);
}
