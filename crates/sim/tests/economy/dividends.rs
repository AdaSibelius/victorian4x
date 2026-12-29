//! Who receives the profit of a building (ADR-018).

use defs::{Control, CountryId, NodeId, PopId, StartPop};
use sim::World;

use crate::setup::*;

const FRANCE: CountryId = CountryId(1);
const PARIS: NodeId = NodeId(2);
const CAPE: NodeId = NodeId(3);

/// Paris after one week in which its 90,000 laborers need 90 coal and its mine makes 30.
///
/// The price rises to 10 * (1 + 0.5 * 0.75 * 60 / 90) = 12.5, so the mine earns 375. Its 500
/// workers cost 0.075 each, 37.5 in all: they need 1 coal, and want 0.5, per 1,000 people, and
/// 20% of them work. From four weeks of that in cash (150), the mine now holds 487.5. That is
/// 337.5 above its reserve of 150, and half of it, 168.75, is paid out.
///
/// The fixture's owners are clerks; `owners_at` lists where France has some, as pops 4 onward.
fn paris_after_a_good_week(owners_at: &[NodeId]) -> World {
    let mut world = world(|defs| {
        defs.professions[LABORERS].basic_needs = vec![amount(COAL, 1.0)];
        defs.scenario.nodes[CAPE].control = Control::Country(FRANCE);
        defs.scenario
            .pops
            .extend(owners_at.iter().map(|&node| StartPop {
                node,
                profession: CLERKS,
                size: 1000,
                enslaved: false,
            }));
    });
    weeks(&mut world, 1);
    assert_close(world.state().buildings.cash[PARIS_MINE], 487.5 - 168.75);
    // 10% of wages and dividends.
    assert_close(world.state().countries.treasury[FRANCE], -50_000.0 + 20.625);
    world
}

/// 4 weeks of 90 coal at 10, less 375 for coal, plus 37.5 in wages after 10% tax.
const LABORERS_WITHOUT_DIVIDEND: f64 = 3600.0 - 375.0 + 33.75;
const DIVIDEND_AFTER_TAX: f64 = 151.875;
/// 4 weeks of 2 grain at 20, unspent because nobody sells grain.
const CLERKS_WITHOUT_DIVIDEND: f64 = 160.0;

#[test]
fn half_the_profit_above_the_reserve_goes_to_owners_at_home_or_elsewhere_in_the_country() {
    for home in [PARIS, CAPE] {
        let world = paris_after_a_good_week(&[home]);
        let wealth = &world.state().pops.wealth;
        assert_close(
            wealth[PopId(4)],
            CLERKS_WITHOUT_DIVIDEND + DIVIDEND_AFTER_TAX,
        );
        assert_close(wealth[PARIS_LABORERS], LABORERS_WITHOUT_DIVIDEND);
    }
}

#[test]
fn owners_at_the_node_come_before_owners_elsewhere() {
    let world = paris_after_a_good_week(&[CAPE, PARIS]);
    let wealth = &world.state().pops.wealth;
    assert_close(wealth[PopId(4)], CLERKS_WITHOUT_DIVIDEND);
    assert_close(
        wealth[PopId(5)],
        CLERKS_WITHOUT_DIVIDEND + DIVIDEND_AFTER_TAX,
    );
}

#[test]
fn without_owners_in_the_country_everyone_at_the_node_shares_the_profit() {
    let world = paris_after_a_good_week(&[]);
    let wealth = &world.state().pops.wealth;
    assert_close(
        wealth[PARIS_LABORERS],
        LABORERS_WITHOUT_DIVIDEND + DIVIDEND_AFTER_TAX,
    );
}
