//! F8: what a government decides about its budget, what that brings in, and what it owes.

use defs::{Command, CountryId, Measure, Posting, Rate, WorldCommand};

use super::{campaign, Window, CAMPAIGN};
use crate::facts::numbers::rounded;
use crate::shell::{Screen, ShellState};

const BRITAIN: CountryId = CountryId(0);

fn treasury(orders: &[WorldCommand]) -> Window {
    let shell = ShellState {
        docked: Some(Screen::Treasury),
        ..ShellState::default()
    };
    let snapshot = match orders {
        [] => CAMPAIGN.clone(),
        orders => campaign(orders),
    };
    Window::new(snapshot, shell).tall()
}

#[test]
fn the_treasury_is_told_to_set_the_rates_or_to_stop() {
    let mut window = treasury(&[]);
    let country = BRITAIN;
    let sent = window.click("The Treasury sets the rates");
    let stop = WorldCommand::AutomateRates { country, on: false };
    assert_eq!(sent, [Command::World(stop)]);
    // The box already shows what was ordered, so another click takes it back.
    window.snapshot.waiting = vec![stop];
    let sent = window.click("The Treasury sets the rates");
    let again = WorldCommand::AutomateRates { country, on: true };
    assert_eq!(sent, [Command::World(again)]);
    // So does a rate chosen by hand, which stops it, too.
    window.snapshot.waiting = vec![WorldCommand::SetRate {
        country,
        rate: Rate::LandTax,
        thousandths: 30,
    }];
    let sent = window.click("The Treasury sets the rates");
    assert_eq!(sent, [Command::World(again)]);
}

#[test]
fn bonds_are_sold_and_bought_back_for_the_amount_in_the_field() {
    let (country, pounds) = (BRITAIN, 10_000);
    let mut window = treasury(&[]);
    assert!(window.settled().shows("The state owes nothing."));
    let borrow = WorldCommand::Borrow { country, pounds };
    assert_eq!(window.click("Borrow"), [Command::World(borrow)]);
    let repay = WorldCommand::Repay { country, pounds };
    assert_eq!(window.click("Repay"), [Command::World(repay)]);
}

#[test]
fn every_lender_has_a_row_with_what_it_is_owed() {
    let (country, lender) = (BRITAIN, BRITAIN);
    let pounds = 3000;
    let mut window = treasury(&[WorldCommand::Borrow { country, pounds }]);
    let lenders = window.snapshot.lenders[country].clone();
    assert!(lenders.contains(&lender), "{lenders:?}");
    let drawn = window.settled();
    for measure in [
        Measure::Bonds { country, lender },
        Measure::BondInterest { country, lender },
        Measure::BondCost { country, lender },
        Measure::Debt(country),
    ] {
        let value = window.facts().value(measure).expect("there is a debt");
        assert!(value > 0.0, "{measure:?}");
        assert!(drawn.shows(&rounded(measure, value)), "{measure:?}");
    }
}

#[test]
fn every_tax_and_every_cost_has_a_line_that_adds_up_to_the_change_of_the_treasury() {
    let mut window = treasury(&[]);
    let facts = window.facts();
    let value = |measure| facts.value(measure).expect("Britain is played");
    let lines = Posting::ALL.map(|posting| value(Measure::WeekPosted(BRITAIN, posting)));
    let net = value(Measure::WeekNet(BRITAIN));
    assert!((lines.iter().sum::<f64>() - net).abs() < 0.01);
    let names = Posting::ALL.map(|posting| facts.cause(posting.cause()));
    let drawn = window.settled();
    for name in names {
        assert!(drawn.shows(&name), "{name}");
    }
}
