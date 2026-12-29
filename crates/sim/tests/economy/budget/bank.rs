//! Price levels and the banks that hold them steady: the only place where money is made.

use defs::{BankRules, Date};

use super::*;
use crate::conservation::money;

/// Until the first day of a month in 1836.
fn until(world: &mut World, month: u8) {
    let end = Date::new(1836, month, 1).expect("a date");
    while world.state().date < end {
        run(world, 1);
    }
}

/// Coal that costs a third of its base price, in a world whose banks are open from the start.
fn cheap_coal(change: impl FnOnce(&mut BankRules)) -> World {
    world(|defs| {
        // 25 of the 150 that the mine at Wigan makes in a week.
        defs.professions[LABORERS].basic_needs = vec![amount(COAL, 1.0)];
        let bank = &mut defs.budget.bank;
        bank.opens_after_months = 0;
        bank.most_notes = 0.5;
        change(bank);
    })
}

/// What a bank makes of the prices paid in January, if they averaged 0.8 before.
fn after_january(paid: f64) -> f64 {
    0.8 + (paid - 0.8) / 6.0
}

#[test]
fn a_bank_lends_new_notes_to_owners_while_prices_are_low() {
    let mut world = cheap_coal(|_| {});
    let coin = money(world.state());
    run(&mut world, 30);
    let paid = world.explain_prices_paid(BRITAIN, None);
    let before = world.clone();
    until(&mut world, 2);
    let prices = after_january(paid);
    assert!(prices < 0.8, "coal is cheap: {paid}");
    let bank = world.state().countries.bank[BRITAIN];
    assert_close(bank.prices_paid, prices);
    // 5% of the gap for each pound in the country, which nobody else changed on that day.
    let all = before.explain_money(BRITAIN, None);
    let notes = 0.05 * (0.8 / prices - 1.0) * all;
    assert!((bank.notes_issued - notes).abs() < 0.01 * notes, "{notes}");
    // The clerks of London are the only owners. They owe 3% a year, and the state gets that.
    let interest = bank.notes_issued * 0.03 / 12.0;
    let savings = &world.state().pops.savings[LONDON_CLERKS];
    assert_close(savings.bank, bank.notes_issued - interest);
    assert_close(posted(&world, Posting::BankProfit), interest);
    assert_explained(bank.notes_issued, |out| world.explain_notes(BRITAIN, out));
    // Everything else is still the coin that was there.
    assert_close(money(world.state()), coin);
}

#[test]
fn a_bank_never_moves_more_than_a_hundredth_of_all_money_in_a_month() {
    let mut world = cheap_coal(|bank| bank.speed = 100.0);
    run(&mut world, 30);
    let all = world.explain_money(BRITAIN, None);
    until(&mut world, 2);
    let issued = world.state().countries.bank[BRITAIN].notes_issued;
    assert!((issued / all - 0.01).abs() < 1e-4, "{issued} of {all}");
}

#[test]
fn notes_stay_below_their_share_of_all_money() {
    let mut world = cheap_coal(|bank| {
        bank.speed = 100.0;
        bank.most_notes = 0.02;
    });
    run(&mut world, 365);
    let share = world.explain_notes_share(BRITAIN, None);
    assert!((0.019..0.0201).contains(&share), "{share}");
    assert_explained(share, |out| world.explain_notes_share(BRITAIN, out));
}

/// People always pay base prices. That is half a percent less than the bank wants, which lends for
/// three months, until a goal of -1% a year makes it more than the bank wants.
fn too_dear(speed: f64, most_change: f64) -> World {
    let mut world = still(|defs| {
        defs.professions[LABORERS].basic_needs = vec![amount(COAL, 1.0)];
        let bank = &mut defs.budget.bank;
        bank.opens_after_months = 0;
        bank.normal_prices = 1.005;
        bank.speed = speed;
        bank.most_notes = 0.9;
        bank.most_change = most_change;
    });
    until(&mut world, 4);
    assert!(world.explain_notes(BRITAIN, None) > 0.0);
    set_rate(&mut world, Rate::PriceGoal, -10);
    world
}

/// Until the first month in which the bank calls notes in, and the day before that.
fn calling_in(world: &mut World) -> World {
    loop {
        let before = world.clone();
        run(world, 1);
        if world.state().countries.bank[BRITAIN].notes_issued < 0.0 {
            return before;
        }
        assert!(world.state().days_elapsed < 2 * 365, "it never does");
    }
}

#[test]
fn a_bank_calls_its_notes_in_when_prices_rise_above_what_it_wants() {
    let mut world = too_dear(100.0, 0.0002);
    let coin = money(world.state());
    let before = calling_in(&mut world);
    let notes = |world: &World| world.explain_notes(BRITAIN, None);
    let all = before.explain_money(BRITAIN, None);
    let called = notes(&before) - notes(&world);
    assert!((called / all - 0.0002).abs() < 1e-6, "{called} of {all}");
    // Owners pay for it, and the notes are gone.
    let savings = &world.state().pops.savings[LONDON_CLERKS];
    let interest = notes(&world) * 0.03 / 12.0;
    assert_close(savings.bank, -called - interest);
    assert_close(money(world.state()), coin);
}

#[test]
fn owners_give_no_more_than_a_fifth_of_their_savings_back_in_a_month() {
    let mut world = too_dear(1e6, 1.0);
    let before = calling_in(&mut world);
    let bank = world.state().countries.bank[BRITAIN];
    let savings = before.state().pops.wealth[LONDON_CLERKS];
    assert!(
        bank.notes_before > savings / 5.0,
        "there is more to call in"
    );
    let called = -bank.notes_issued / savings;
    assert!((called - 0.2).abs() < 1e-3, "{called}");
}

#[test]
fn normal_prices_wages_and_freight_costs_follow_what_people_pay() {
    let mut world = cheap_coal(|bank| {
        bank.price_level_speed = 0.03;
        bank.most_notes = 0.0;
    });
    let road = |world: &World| world.explain_freight_cost(ROAD, None);
    let start = road(&world);
    run(&mut world, 30);
    let paid = world.explain_prices_paid(BRITAIN, None);
    until(&mut world, 2);
    let level = 1.0 + 0.03 * (after_january(paid) / 0.8 - 1.0);
    assert!(level < 1.0);
    let state = world.state();
    assert_close(state.countries.bank[BRITAIN].level, level);
    assert_close(state.nodes.level[WIGAN], level);
    assert_close(road(&world), start * level);
    // Nobody rules the Cape, where the mean of all countries holds.
    let french = state.countries.bank[FRANCE].level;
    assert_close(state.nodes.level[NodeId(3)], (level + french) / 2.0);
    // Nobody trades grain, so its price goes back to normal.
    run(&mut world, 7);
    let market = &world.state().nodes.market[WIGAN];
    let price = market.price[IRON];
    assert_explained(price, |out| world.explain_price(WIGAN, IRON, out));
}

#[test]
fn a_goal_for_prices_adds_up_over_a_year() {
    let mut world = cheap_coal(|_| {});
    set_rate(&mut world, Rate::PriceGoal, 30);
    run(&mut world, 366);
    let bank = &world.state().countries.bank;
    // Twelve months of a 12th root.
    assert_close(bank[BRITAIN].prices_wanted, 0.8 * 1.03);
    assert_close(bank[FRANCE].prices_wanted, 0.8);
    let wanted = bank[BRITAIN].prices_wanted;
    assert_explained(wanted, |out| world.explain_prices_wanted(BRITAIN, out));
}
