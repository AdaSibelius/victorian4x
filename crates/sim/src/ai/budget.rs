//! What a country takes of its people's income.

use defs::{CountryId, Defs, WorldCommand};

use super::order;
use crate::state::State;

/// A step up while the treasury is short of money, and a step down while it lies idle there. The
/// law of the country may stop it earlier than the rules do.
pub(super) fn adjust_tax(state: &mut State, defs: &Defs, country: CountryId) {
    let rules = &defs.ai.budget;
    let (treasury, rate) = (
        state.countries.treasury[country],
        state.countries.income_tax[country],
    );
    let wanted = if treasury < rules.scarce {
        (rate + rules.step).min(rules.most_tax).max(rate)
    } else if treasury > rules.ample {
        (rate - rules.step).max(rules.least_tax).min(rate)
    } else {
        return;
    };
    let permille = (wanted * 1000.0).round() as u16;
    if permille != (rate * 1000.0).round() as u16 {
        order(
            state,
            defs,
            WorldCommand::SetIncomeTax { country, permille },
        );
    }
}
