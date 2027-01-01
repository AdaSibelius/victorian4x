//! What countries that nobody plays do for companies, and what they sell them (issue #89).

use defs::WeeklyBudget;

use super::*;

/// Founded after the miners.
const SECOND: CompanyId = CompanyId(3);

/// Britain acts on its own, and only for companies. It counts as spending and taking in 100 pounds a
/// week whatever happens, so it wants to hold 1,300, and a year of its revenue is 5,200. Nobody lends
/// it anything.
fn rival(defs: &mut Defs, treasury: f64) {
    defs.ai.enabled = true;
    defs.ai.industry.reserve_weeks = 1e9;
    defs.scenario.player = Some(FRANCE);
    let britain = &mut defs.scenario.countries[BRITAIN];
    britain.treasury = treasury;
    britain.weekly = Some(WeeklyBudget {
        revenue: 100.0,
        regular_spending: 100.0,
    });
    defs.budget.reserve.average_weeks = 1e300;
    defs.budget.bonds.lending_share = 0.0;
}

/// Britain pays 10% of what companies build, and owes so many pounds, for which nobody wants
/// interest.
fn subsidizing(treasury: f64, owed: f64, change: impl FnOnce(&mut Defs)) -> World {
    world(|defs| {
        rival(defs, treasury);
        defs.budget.rates.income_tax.start = 0.0;
        defs.budget.rates.subsidy.start = 0.1;
        defs.budget.bonds.interest = 0.0;
        defs.budget.bonds.interest_per_year_owed = 0.0;
        defs.scenario.countries[BRITAIN].debts = vec![(FRANCE, owed)];
        change(defs);
    })
}

/// The subsidy after the first of each of the next months.
fn subsidies(world: &mut World, months: usize) -> Vec<f64> {
    let mut found = Vec::new();
    while found.len() < months {
        run(world, 1);
        if world.state().date.is_first_of_month() {
            found.push(world.state().countries.rates[BRITAIN].subsidy);
        }
    }
    found
}

#[test]
fn a_rival_subsidizes_companies_more_while_its_treasury_is_full_and_its_debt_small() {
    // The reserve is 1,300 pounds, and three quarters of it 975. A year of revenue is 5,200, and a
    // quarter more 6,500.
    for (treasury, owed, expected) in [
        (1300.0, 5200.0, 0.15),
        (1299.0, 5200.0, 0.1),
        (1300.0, 5201.0, 0.1),
        (975.0, 6500.0, 0.1),
        (974.0, 5200.0, 0.05),
        (1300.0, 6501.0, 0.05),
    ] {
        let mut world = subsidizing(treasury, owed, |_| {});
        assert_eq!(
            subsidies(&mut world, 1),
            [expected],
            "{treasury} pounds held and {owed} owed"
        );
    }
}

#[test]
fn subsidies_of_rivals_end_at_a_quarter_and_at_nothing() {
    let mut rich = subsidizing(1300.0, 1000.0, |_| {});
    assert_eq!(subsidies(&mut rich, 5), [0.15, 0.2, 0.25, 0.25, 0.25]);
    let mut poor = subsidizing(900.0, 1000.0, |_| {});
    assert_eq!(subsidies(&mut poor, 4), [0.05, 0.0, 0.0, 0.0]);
}

#[test]
fn nobody_changes_the_subsidy_of_a_player() {
    let mut world = subsidizing(1300.0, 1000.0, |defs| {
        defs.scenario.player = Some(BRITAIN);
    });
    assert_eq!(subsidies(&mut world, 3), [0.1; 3]);
}

/// Britain pays officials, so its treasury holds less than its reserve some months after the start.
/// Until then, the owners of the mine of Wigan and of what `change` adds found their companies.
fn running_short(treasury: f64, change: impl FnOnce(&mut Defs)) -> World {
    mining(|defs| {
        defs.budget.rates.income_tax.start = 0.0;
        defs.livelihoods.officials.per_thousand = 100.0;
        defs.livelihoods.officials.professions = vec![LABORERS];
        rival(defs, treasury);
        change(defs);
    })
}

/// Its owners earn less than those of the mine, but what it is equipped with is worth more.
fn an_ironworks(defs: &mut Defs) {
    defs.professions[LABORERS].basic_needs = vec![amount(COAL, 5.0), amount(IRON, 1.0)];
    defs.methods[SMELTING].equipment = vec![amount(IRON, 100.0)];
    defs.scenario.buildings.push(StartBuilding {
        node: WIGAN,
        building: BuildingTypeId(1),
        method: SMELTING,
        level: 1,
    });
}

/// Everything that Britain sells within so many days: on which day, to whom, and for how much. No
/// money is made or lost by it.
fn sales(world: &mut World, days: u32) -> Vec<(u64, CompanyId, f64)> {
    let (mut sales, before) = (Vec::new(), money(world.state()));
    for _ in 0..days {
        let known = world.state().companies.charters.clone();
        run(world, 1);
        let state = world.state();
        for (place, charter) in &state.companies.charters {
            if known.get(place) != Some(charter) {
                let fee = -state.companies.accounts[charter.company].charter_fees;
                assert_close(posted(world, Posting::CharterFees), fee);
                sales.push((state.days_elapsed, charter.company, fee));
            }
        }
    }
    assert_close(money(world.state()), before);
    sales
}

#[test]
fn a_rival_short_of_money_sells_a_charter_a_year_first_to_whoever_pays_the_most() {
    let mut world = running_short(62_000.0, |defs| {
        an_ironworks(defs);
        // So little that both can pay it.
        defs.companies.charters.fee_share = 0.01;
    });
    let sales = sales(&mut world, 550);
    let [(first, ironworks, most), (second, miners, less)] = sales[..] else {
        panic!("{sales:?}");
    };
    assert_eq!([ironworks, miners], [SECOND, MINERS]);
    assert!(most > less && less > 0.0, "{sales:?}");
    // Both companies were there by 1 March, but there was money until April.
    assert!(first > 91, "{sales:?}");
    assert!((365..400).contains(&(second - first)), "{sales:?}");
}

#[test]
fn a_rival_sells_no_charter_to_companies_that_compete_or_with_a_full_treasury() {
    let competing = |defs: &mut Defs| {
        another_mine(defs);
        defs.companies.founding.rivals = 2;
    };
    let mut world = running_short(25_000.0, competing);
    assert_eq!(sales(&mut world, 400), []);
    assert!(world.state().companies.is_open(SECOND));
    let mut world = running_short(1e6, another_mine);
    assert_eq!(sales(&mut world, 400), []);
    assert!(world.state().companies.is_open(MINERS));
    // Otherwise it would have.
    let mut world = running_short(25_000.0, another_mine);
    assert_eq!(sales(&mut world, 400).len(), 1);
}

#[test]
fn nobody_sells_charters_for_a_player() {
    let mut world = running_short(25_000.0, |defs| {
        another_mine(defs);
        defs.scenario.player = Some(BRITAIN);
    });
    assert_eq!(sales(&mut world, 400), []);
}
