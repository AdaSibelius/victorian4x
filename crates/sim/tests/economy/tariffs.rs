//! Borders make goods dearer, and pay the treasury behind them.

use defs::{Cause, Control, CountryId, WorldCommand};
use sim::{Posting, World};

use crate::common::BRITAIN;
use crate::setup::*;

const FRANCE: CountryId = CountryId(1);

/// `coal_for_london` with London in French hands.
fn across_a_border(freight: f64, tariff: f64) -> World {
    coal_for_london(freight, |defs| {
        defs.scenario.nodes[LONDON].control = Control::Country(FRANCE);
        defs.economy.freight.starting_tariff = tariff;
    })
}

fn set_tariff(world: &mut World, permille: u16) {
    let command = WorldCommand::SetTariff {
        country: FRANCE,
        partner: BRITAIN,
        good: COAL,
        permille,
    };
    world.submit(command).expect("both countries exist");
}

#[test]
fn a_tariff_counts_as_a_cost_of_the_trade() {
    // The spread is 7.5, and 10% of the 6.25 paid at Wigan is 0.625.
    for (freight, tariff, moves) in [(7.0, 0.0, true), (7.0, 0.1, false), (6.8, 0.1, true)] {
        let mut world = across_a_border(freight, tariff);
        weeks(&mut world, 1);
        let moved = world.state().in_transit().count() > 0;
        assert_eq!(moved, moves, "{freight}, {tariff}");
    }
    // The same goods within one country pay nothing.
    let mut home = coal_for_london(7.0, |defs| defs.economy.freight.starting_tariff = 0.1);
    weeks(&mut home, 1);
    assert_eq!(home.state().shipments[0].duty, None);
}

/// Units that crossed the border, pounds of tariffs, and the average price in London over
/// eight weeks.
fn eight_weeks(world: &mut World) -> (f64, f64, f64) {
    let (mut units, mut pounds, mut price) = (0.0, 0.0, 0.0);
    for _ in 0..8 {
        weeks(world, 1);
        let state = world.state();
        let departed = state.shipments.iter();
        let departed = departed.filter(|shipment| shipment.departed == state.days_elapsed);
        units += departed.map(sim::Shipment::amount).sum::<f64>();
        let posted = state.countries.ledger[FRANCE].posted[Posting::Tariffs as usize];
        assert_close(world.explain_tariff_revenue(FRANCE, None), posted);
        assert_eq!(world.explain_tariff_revenue(BRITAIN, None), 0.0);
        pounds += posted;
        price += state.nodes.market[LONDON].price[COAL] / 8.0;
    }
    (units, pounds, price)
}

#[test]
fn raising_a_border_tariff_cuts_the_flow_raises_the_domestic_price_and_adds_revenue() {
    let mut low = across_a_border(6.4, 0.1);
    // Until the first shipments are sold and prices have settled.
    weeks(&mut low, 26);
    let mut high = low.clone();
    set_tariff(&mut high, 1000);
    // The coal already on its way was sent under the old tariff.
    for world in [&mut low, &mut high] {
        weeks(world, 4);
    }
    let (units_low, pounds_low, price_low) = eight_weeks(&mut low);
    let (units_high, pounds_high, price_high) = eight_weeks(&mut high);
    assert!(
        units_high < 0.95 * units_low && units_high > 0.0,
        "{units_low} units before, {units_high} after"
    );
    assert!(
        price_high > 1.05 * price_low,
        "{price_low} pounds before, {price_high} after"
    );
    assert!(
        pounds_high > pounds_low && pounds_low > 0.0,
        "{pounds_low} pounds of tariffs before, {pounds_high} after"
    );
}

#[test]
fn tariff_revenue_is_explained_by_partner_and_good() {
    let mut world = across_a_border(6.4, 0.1);
    let treasury = world.state().countries.treasury[FRANCE];
    weeks(&mut world, 1);
    let mut terms = Vec::new();
    let revenue = world.explain_tariff_revenue(FRANCE, Some(&mut terms));
    // 10% of 6.25 on each unit sent.
    assert_close(revenue, world.state().shipments[0].amount() * 0.625);
    let partner = BRITAIN;
    assert_eq!(terms.len(), 1);
    assert_eq!(
        terms[0].cause,
        Cause::TariffOn {
            partner,
            good: COAL
        }
    );
    assert!(world.state().countries.treasury[FRANCE] > treasury + revenue);
}
