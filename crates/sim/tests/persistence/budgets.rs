//! Rates, bonds, and notes in saves, and what saves from before them gain.

use std::sync::Arc;

use defs::{BudgetDef, NodeId, PopId, ProfessionId, Rate, StartPop, WorldCommand};
use sim::{Bank, World};

use crate::campaign::FRANCE;
use crate::common::{fixture_defs, run, BRITAIN};

/// `indebted_campaign()`, written when saves were at version 11. Never regenerate it.
const SAVE_V11: &[u8] = include_bytes!("../fixtures/save_v11.bin");
const SAVE_V10: &[u8] = include_bytes!("../fixtures/save_v10.bin");

const PARIS: NodeId = NodeId(2);
const CLERKS: ProfessionId = ProfessionId(1);
const LONDON_CLERKS: PopId = PopId(0);

/// Two months and a day in which Britain, short of money, sold bonds at home and in France
/// and sets its rates by hand, while banks in both countries lend notes.
pub fn indebted_campaign() -> World {
    let mut defs = (*fixture_defs()).clone();
    defs.budget = BudgetDef::standard();
    defs.budget.bank.opens_after_months = 0;
    defs.scenario.countries[BRITAIN].treasury = 1300.0;
    defs.scenario.pops.push(StartPop {
        node: PARIS,
        profession: CLERKS,
        size: 20_000,
        enslaved: false,
    });
    let mut world = World::new(Arc::new(defs), 42);
    let country = BRITAIN;
    let pounds = 1500;
    assert_eq!(
        world.submit(WorldCommand::Borrow { country, pounds }),
        Ok(())
    );
    let goal = WorldCommand::SetRate {
        country,
        rate: Rate::PriceGoal,
        thousandths: 20,
    };
    assert_eq!(world.submit(goal), Ok(()));
    run(&mut world, 61);
    world
}

#[test]
fn a_version_11_save_loads_with_its_rates_its_bonds_and_its_notes() {
    let mut world = World::load(SAVE_V11).expect("version 11 saves stay readable");
    let countries = &world.state().countries;
    assert_eq!((world.state().days_elapsed, world.state().seed), (61, 42));
    assert_eq!(countries.rates[BRITAIN].price_goal, 0.02);
    assert_eq!(countries.rates[FRANCE].price_goal, 0.0);
    assert!(!countries.automated[BRITAIN] && countries.automated[FRANCE]);
    for lender in [BRITAIN, FRANCE] {
        assert!(countries.debt[BRITAIN].loans[&lender].owed > 0.0);
    }
    let bank = countries.bank[BRITAIN];
    assert!(bank.notes_before > 0.0 && bank.notes_issued > 0.0);
    assert!(bank.level < 1.0 && bank.prices_wanted > 0.8);
    assert!(world.state().pops.savings[LONDON_CLERKS].bank > 0.0);
    // Lenders are paid on the first of the next month.
    run(&mut world, 31);
    let posted = world.explain_posting(BRITAIN, defs::Posting::Interest, None);
    assert!(posted < 0.0);
}

#[test]
fn a_version_10_save_keeps_its_money_and_starts_without_debt_notes_or_new_taxes() {
    let mut world = World::load(SAVE_V10).expect("version 10 saves stay readable");
    let budget = world.defs().budget.clone();
    assert_eq!(budget.bonds, BudgetDef::standard().bonds);
    let countries = &world.state().countries;
    for country in [BRITAIN, FRANCE] {
        let rates = &countries.rates[country];
        assert_eq!(rates.income_tax, 0.1);
        for rate in Rate::ALL
            .into_iter()
            .filter(|rate| *rate != Rate::IncomeTax)
        {
            assert_eq!(rates[rate], 0.0, "{rate:?}");
        }
        assert!(!countries.automated[country]);
        assert!(countries.debt[country].loans.is_empty());
        let unopened = Bank {
            notes_before: 0.0,
            notes_issued: 0.0,
            prices_paid: 0.8,
            prices_wanted: 0.8,
            level: 1.0,
        };
        assert_eq!(countries.bank[country], unopened);
        // It gained lines, but the sum is what it was.
        let ledger = &countries.ledger[country];
        let sum = ledger.opening + ledger.posted.iter().sum::<f64>();
        assert!((sum - countries.treasury[country]).abs() < 1e-6);
    }
    assert!(world.state().nodes.level.iter().all(|level| *level == 1.0));
    // France owes nobody in particular what it spent on credit under the old rules. That it pays
    // off, and nothing new is added to it.
    let treasury = |world: &World| world.state().countries.treasury[FRANCE];
    let before = treasury(&world);
    assert!(before < 0.0);
    for _ in 0..10 {
        let month = treasury(&world);
        run(&mut world, 35);
        assert!(treasury(&world) >= month);
    }
    assert!(treasury(&world) > before);
    assert!(world.state().countries.treasury[BRITAIN] > 0.0);
}
