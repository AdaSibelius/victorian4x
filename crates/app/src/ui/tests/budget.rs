//! F8: what a government decides about its budget, what that brings in, and what it owes.

use std::sync::Arc;

use defs::{Cause, Command, CountryId, Defs, Interrupt, Measure, Posting, Rate, WorldCommand};
use sim::World;

use super::{campaign, watched, Window, CAMPAIGN, CHANNEL_1836, QUIET_1836};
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
    // A week into the campaign, when the treasury has not had to borrow yet.
    window.snapshot = watched(World::new(Arc::clone(&CHANNEL_1836), 42), 7);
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

/// Britain on the day it goes bankrupt, because it never has enough to pay its interest.
fn bankrupt() -> (World, Window) {
    let mut defs = Defs::clone(&QUIET_1836);
    // It misses one month, and sells no bonds to pay with.
    defs.budget.bonds.patience_months = 1;
    defs.budget.reserve.borrow_below = 0.0;
    let mut world = World::new(Arc::new(defs), 42);
    let country = BRITAIN;
    let pounds = 1_000_000;
    let borrow = WorldCommand::Borrow { country, pounds };
    world.submit(borrow).expect("it owes nothing yet");
    for (rate, thousandths) in [
        (Rate::IncomeTax, 0),
        (Rate::LandTax, 0),
        (Rate::Schools, 5_000),
    ] {
        let set = WorldCommand::SetRate {
            country,
            rate,
            thousandths,
        };
        world.submit(set).expect("the law allows it");
    }
    let happened = Some(Interrupt::Bankrupt(BRITAIN));
    while world.state().log.last().map(|entry| entry.interrupt) != happened {
        assert!(world.state().days_elapsed < 400, "it still pays");
        world.tick_day();
    }
    let snapshot = watched(world.clone(), 0);
    let mut window = treasury(&[]);
    window.snapshot = snapshot;
    (world, window)
}

#[test]
fn a_bankrupt_state_sees_until_when_nobody_lends_and_no_rate() {
    let (world, mut window) = bankrupt();
    let asked = Measure::InterestAsked(BRITAIN);
    let rate = rounded(
        asked,
        window.facts().value(asked).expect("Britain is played"),
    );
    let since = format!("Bankrupt since {}", world.state().date);
    let mut open_again = world.state().date;
    let debt = &world.state().countries.debt[BRITAIN];
    for _ in world.state().days_elapsed..debt.shut_until {
        open_again = open_again.next_day();
    }
    let until = format!("Nobody lends until {open_again}");
    let shown = |window: &mut Window, text: &str| {
        let drawn = window.settled();
        drawn.texts.iter().filter(|it| it.text == text).count()
    };
    // At the top of the page, and where the bonds are.
    assert_eq!(shown(&mut window, &since), 1);
    assert_eq!(shown(&mut window, &until), 2);
    assert_eq!(shown(&mut window, "Lenders ask for"), 0);
    assert_eq!(shown(&mut window, &rate), 0, "{rate}");
    // The order would be refused.
    let borrow = WorldCommand::Borrow {
        country: BRITAIN,
        pounds: 10_000,
    };
    assert!(world.clone().submit(borrow).is_err());
    assert_eq!(window.click("Borrow"), []);

    window.snapshot.date = open_again;
    assert_eq!(shown(&mut window, &since), 0);
    assert_eq!(shown(&mut window, "Lenders ask for"), 1);
    assert_eq!(window.click("Borrow"), [Command::World(borrow)]);
}

#[test]
fn a_state_too_deep_in_debt_sees_that_nobody_lends_and_no_rate() {
    let mut window = treasury(&[]);
    let owe = |window: &mut Window, years: f64| {
        let owed = window
            .snapshot
            .figures
            .get_mut(&Measure::DebtYears(BRITAIN));
        owed.expect("Britain is played").value = years;
    };
    // `most_years` of the budget rules is 20.
    owe(&mut window, 19.9);
    assert!(window.settled().shows("Lenders ask for"));
    owe(&mut window, 20.0);
    let drawn = window.settled();
    assert!(drawn.shows("Nobody lends to a state that owes 20 years of revenue"));
    assert!(!drawn.shows("Lenders ask for"));
}

#[test]
fn an_excise_leads_to_the_rate_that_took_the_most() {
    let set = |rate, thousandths| WorldCommand::SetRate {
        country: BRITAIN,
        rate,
        thousandths,
    };
    let cases = [
        ([50, 0], Rate::Necessities),
        ([0, 50], Rate::Comforts),
        // Far more is spent on needs than on comforts where both are bought.
        ([50, 1], Rate::Necessities),
    ];
    for ([needs, comforts], rate) in cases {
        let orders = [set(Rate::Necessities, needs), set(Rate::Comforts, comforts)];
        let snapshot = campaign(&orders);
        let paid = |id: &defs::PopId| {
            let terms = &snapshot.figures[&Measure::Wealth(*id)].terms;
            let paid = |cause| {
                terms
                    .iter()
                    .any(|it| it.cause == cause && it.amount < -0.01)
            };
            [
                Cause::ExcisePaid,
                Cause::BasicPurchases,
                Cause::LuxuryPurchases,
            ]
            .map(paid)
                == [true; 3]
        };
        let of_britain =
            |id: &defs::PopId| snapshot.owners[snapshot.pops[*id].node] == Some(BRITAIN);
        let pop = snapshot.pops.ids().filter(of_britain).find(paid);
        let pop = pop.expect("someone buys both");
        let mut window = Window::new(snapshot, ShellState::default());
        window.shell.select(Measure::Wealth(pop));
        window.click("Excise");
        let chosen = window.shell.selection.and_then(|chosen| chosen.measure);
        assert_eq!(
            chosen,
            Some(Measure::Rate(BRITAIN, rate)),
            "{needs}, {comforts}"
        );
    }
}
