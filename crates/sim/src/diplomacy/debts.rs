//! What a state that no longer pays its lenders abroad has to put up with.

use defs::{CountryId, Defs, Posting, TreatyId, TreatyTerms};

use super::end;
use crate::economy;
use crate::state::State;

/// Whether `debtor` owes money to people of `lender` and does not pay them as it promised.
pub(crate) fn is_in_default(state: &State, debtor: CountryId, lender: CountryId) -> bool {
    let debt = &state.countries.debt[debtor];
    let stopped = debt.months_missed > 0 || state.days_elapsed < debt.shut_until;
    let served = || {
        let mut treaties = state.diplomacy.in_force();
        treaties.any(|(_, treaty)| {
            treaty.terms == TreatyTerms::DebtService && treaty.countries == [lender, debtor]
        })
    };
    debtor != lender && stopped && debt.loans.contains_key(&lender) && !served()
}

/// Part of the tariffs of the last weekly settlement goes to the lenders. The treaty ends with the
/// debt.
pub(super) fn serve(state: &mut State, defs: &Defs) {
    let in_force = state.diplomacy.in_force();
    let treaties = in_force.filter(|(_, treaty)| treaty.terms == TreatyTerms::DebtService);
    let treaties: Vec<(TreatyId, [CountryId; 2])> = treaties
        .map(|(id, treaty)| (id, treaty.countries))
        .collect();
    for (treaty, [lender, debtor]) in treaties {
        let tariffs = state.countries.ledger[debtor].posted[Posting::Tariffs as usize];
        let pounds = tariffs * defs.diplomacy.pressure.debt_service_share;
        economy::repay_lender(state, defs, debtor, lender, pounds);
        if !state.countries.debt[debtor].loans.contains_key(&lender) {
            end(state, defs, treaty);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use defs::{Demand, Demands, WarId, WorldCommand};

    use super::*;
    use crate::{CommandRejection, World};

    const LENDER: CountryId = CountryId(0);
    const DEBTOR: CountryId = CountryId(1);

    fn owed(world: &World) -> f64 {
        let loans = &world.state.countries.debt[DEBTOR].loans;
        loans.get(&LENDER).map_or(0.0, |loan| loan.owed)
    }

    /// The debtor owes 100 pounds, and has a treasury of 1,000.
    fn lent() -> World {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../defs/tests/fixtures/valid");
        let defs = defs::load_defs(&data).expect("the fixture is valid");
        let mut world = World::new(Arc::new(defs), 42);
        world.state.countries.treasury[DEBTOR] = 1000.0;
        let loans = &mut world.state.countries.debt[DEBTOR].loans;
        loans.entry(LENDER).or_default().owed = 100.0;
        world
    }

    fn demand(world: &mut World) -> Result<(), CommandRejection> {
        world.submit(WorldCommand::StartPlay {
            country: LENDER,
            target: DEBTOR,
            demands: Demands::new(&[Demand::DebtService]).expect("one is not too many"),
        })
    }

    #[test]
    fn lenders_can_demand_the_tariffs_of_a_state_that_stopped_paying_until_they_are_paid_back() {
        let mut world = lent();
        assert_eq!(demand(&mut world), Err(CommandRejection::NothingOwed));
        world.state.countries.debt[DEBTOR].shut_until = 5 * 365;
        assert_eq!(demand(&mut world), Ok(()));
        world.tick_day();
        let concede = WorldCommand::Concede {
            country: DEBTOR,
            war: WarId(0),
        };
        assert_eq!(world.submit(concede), Ok(()));
        world.tick_day();
        assert_eq!(owed(&world), 100.0);

        // Half of the tariffs.
        let defs = Arc::clone(&world.defs);
        for (tariffs, left) in [(120.0, 40.0), (0.0, 40.0), (200.0, 0.0)] {
            let state = &mut world.state;
            state.countries.open_ledgers();
            state.countries.post_tariff(DEBTOR, tariffs);
            let before = state.countries.treasury[DEBTOR];
            let debt = owed(&world);
            serve(&mut world.state, &defs);
            assert!((owed(&world) - left).abs() < 1e-9, "{}", owed(&world));
            let paid = before - world.state.countries.treasury[DEBTOR];
            assert!((paid - (debt - left)).abs() < 1e-9, "{paid}");
        }
        let mut in_force = world.state.diplomacy.in_force();
        assert!(!in_force.any(|(_, treaty)| treaty.terms == TreatyTerms::DebtService));
    }
}
