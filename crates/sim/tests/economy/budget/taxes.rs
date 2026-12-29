//! What each tax takes, and what it costs those who pay it.

use defs::Control;

use super::*;

/// Laborers at Wigan, who are 25,000, and their basic needs of 1 coal for 1,000 people cost 250
/// pounds a week. They have half of that, and nobody pays them wages before the market opens.
fn hungry_for_coal(necessities: i16) -> World {
    let mut world = still(|defs| {
        defs.professions[LABORERS].basic_needs = vec![amount(COAL, 1.0)];
        defs.professions[LABORERS].luxury_needs.clear();
        defs.economy.population.savings_weeks = 0.5;
    });
    set_rate(&mut world, Rate::Necessities, necessities);
    weeks(&mut world, 1);
    world
}

#[test]
fn an_excise_on_necessities_leaves_the_poor_with_less_to_eat() {
    let (free, taxed) = (hungry_for_coal(0), hungry_for_coal(250));
    let fed = |world: &World| world.state().pops.basic[WIGAN_LABORERS][0];
    assert_close(fed(&free), 0.5);
    // 125 pounds buy 100 pounds worth of coal, and 25 of excise.
    assert_close(fed(&taxed), 0.4);
    assert_close(posted(&taxed, Posting::NecessityExcise), 25.0);
    assert_close(posted(&free, Posting::NecessityExcise), 0.0);
    let life = |world: &World| world.explain_standard_of_living(WIGAN_LABORERS, None);
    assert!(life(&taxed) < life(&free));
    let savings = &taxed.state().pops.savings[WIGAN_LABORERS];
    assert_close(savings.excise, -25.0);
    let wealth = taxed.state().pops.wealth[WIGAN_LABORERS];
    assert_explained(wealth, |out| taxed.explain_wealth(WIGAN_LABORERS, out));
    // Those who pay it notice that their wages buy less.
    let wage = |world: &World| world.explain_real_wage(WIGAN_LABORERS, None);
    assert_close(wage(&taxed), wage(&free) / 1.25);
}

#[test]
fn an_excise_on_comforts_makes_people_buy_fewer_of_them() {
    let run = |comforts| {
        let mut world = still(|defs| {
            // They live on air, so that all of their savings are for comforts.
            defs.professions[LABORERS].basic_needs.clear();
            defs.professions[LABORERS].luxury_needs = vec![amount(COAL, 0.5)];
            defs.scenario.pops[0].size = 10;
        });
        // Wages of one week. Then comforts.
        set_rate(&mut world, Rate::Comforts, comforts);
        weeks(&mut world, 2);
        world
    };
    let (free, taxed) = (run(0), run(250));
    let spent = |world: &World| {
        let savings = &world.state().pops.savings[WIGAN_LABORERS];
        (-savings.luxuries, -savings.excise)
    };
    let (budget, nothing) = spent(&free);
    assert!(budget > 0.0);
    assert_close(nothing, 0.0);
    // The same money, of which a fifth goes to the state.
    let (paid, excise) = spent(&taxed);
    assert_close(paid, 0.8 * budget);
    assert_close(excise, 0.2 * budget);
    assert_close(posted(&taxed, Posting::ComfortExcise), excise);
}

/// 1,000 plots at Wigan on which tenants pay a quarter of the harvest to the clerks of London.
fn tenants(savings_weeks: f64, land_tax: i16) -> World {
    let mut world = still(|defs| {
        defs.scenario.countries[BRITAIN].laws = vec![defs::LawId(7)];
        defs.scenario.nodes[WIGAN].plots = 1000;
        defs.livelihoods.land.share_of_needs = 0.8;
        defs.livelihoods.land.landlords = vec![CLERKS];
        defs.scenario.buildings.clear();
        defs.economy.population.savings_weeks = savings_weeks;
    });
    set_rate(&mut world, Rate::LandTax, land_tax);
    weeks(&mut world, 1);
    world
}

#[test]
fn a_land_tax_falls_on_landlords_by_their_rent_and_on_farmers_by_the_rest() {
    let world = tenants(4.0, 100);
    // Plots for 5,000 people yield 80% of 3 grain at 20 for 1,000 of them.
    let harvest = 0.8 * 5.0 * 60.0;
    assert_close(posted(&world, Posting::LandTax), 0.1 * harvest);
    let savings = &world.state().pops.savings;
    assert_close(savings[WIGAN_LABORERS].land_tax, -0.1 * 0.75 * harvest);
    assert_close(savings[LONDON_CLERKS].land_tax, -0.1 * 0.25 * harvest);
    for pop in [WIGAN_LABORERS, LONDON_CLERKS] {
        let wealth = world.state().pops.wealth[pop];
        assert_explained(wealth, |out| world.explain_wealth(pop, out));
        let untaxed = tenants(4.0, 0);
        assert!(wealth < untaxed.state().pops.wealth[pop]);
    }
}

#[test]
fn nobody_pays_more_land_tax_than_they_have() {
    let world = tenants(0.0, 100);
    assert_close(posted(&world, Posting::LandTax), 0.0);
    let mut purses = world.state().pops.wealth.iter();
    assert!(purses.all(|purse| *purse >= 0.0));
}

/// The way from Wigan to London is a sea lane, and London has a port. Nobody works at the mine that
/// it belongs to.
fn by_sea(defs: &mut Defs) {
    defs.link_modes[defs::LinkModeId(0)].sea = true;
    let mut port = defs.scenario.buildings[0].clone();
    port.node = LONDON;
    defs.scenario.buildings.push(port);
}

#[test]
fn port_dues_as_high_as_the_gap_between_two_prices_end_the_trade() {
    // The spread between the ports is 7.5, and coal weighs 2 tons per unit. Freight takes 6.8, and
    // each port gets its own dues for every ton.
    let shipped = |dues: i16| {
        let mut world = coal_for_london(6.8, |defs| {
            by_sea(defs);
        });
        set_rate(&mut world, Rate::PortDues, dues);
        weeks(&mut world, 1);
        let tons: f64 = world
            .state()
            .shipments
            .iter()
            .map(|s| 2.0 * s.amount())
            .sum();
        assert_close(
            posted(&world, Posting::PortDues),
            2.0 * tons * f64::from(dues) / 1000.0,
        );
        tons
    };
    let free = shipped(0);
    let taxed = shipped(100);
    assert!(0.0 < taxed && taxed <= free, "{taxed} of {free}");
    // 4 times 0.2 is more than the 0.7 that a merchant would earn.
    assert_close(shipped(200), 0.0);
}

#[test]
fn foreign_ports_charge_their_own_dues() {
    let mut world = coal_for_london(1.0, |defs| {
        by_sea(defs);
        defs.scenario.nodes[LONDON].control = Control::Country(FRANCE);
    });
    set_rate(&mut world, Rate::PortDues, 200);
    weeks(&mut world, 1);
    let tons: f64 = world
        .state()
        .shipments
        .iter()
        .map(|s| 2.0 * s.amount())
        .sum();
    assert!(tons > 0.0);
    assert_close(posted(&world, Posting::PortDues), 0.2 * tons);
    let french = world.explain_posting(FRANCE, Posting::PortDues, None);
    assert_close(french, 0.0);
}
