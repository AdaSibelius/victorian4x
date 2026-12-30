//! Turning inputs into outputs.

use defs::{BuildingId, Cause, Corporate, Defs, GoodId, Term};

use super::labor::Payroll;
use super::{companies, equipment};
use crate::explain::Sum;
use crate::state::{Run, State};

pub(super) fn produce(state: &mut State, defs: &Defs, payroll: &Payroll) {
    state.companies.skill = companies::skill(state, defs);
    for building in state.buildings.node.ids() {
        let method = state.buildings.method[building];
        let mut run = Run {
            method,
            level: state.buildings.level[building],
            harvest: state.nodes.harvest[state.buildings.node[building]],
            staffing: payroll.staffing[building],
            input_fill: 1.0,
            equipment_factor: equipment::explain_condition(state, defs, building, None),
        };
        let inputs = &mut state.buildings.inputs[building];
        let wanted = activity(defs, &run);
        for input in &defs.methods[method].inputs {
            let needed = input.amount * wanted;
            if needed > inputs[input.good] {
                run.input_fill = run.input_fill.min(inputs[input.good] / needed);
            }
        }
        let done = activity(defs, &run);
        for input in &defs.methods[method].inputs {
            // Rounding may ask for a trace more than the store holds.
            inputs[input.good] = (inputs[input.good] - input.amount * done).max(0.0);
        }
        let skill = state.companies.skill_of(building);
        for output in &defs.methods[method].outputs {
            state.buildings.outputs[building][output.good] +=
                explain_output(defs, &run, skill, output.good, None);
        }
        state.buildings.last_run[building] = Some(run);
    }
}

/// ADR-006: `level * base_output * throughput * staffing * input_fill * equipment_factor`.
/// For crops, the harvest scales `base_output`. `skill` is what a company with several businesses gets
/// out of each on top.
pub(crate) fn explain_output(
    defs: &Defs,
    run: &Run,
    skill: f64,
    good: GoodId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let outputs = &defs.methods[run.method].outputs;
    let Some(output) = outputs.iter().find(|output| output.good == good) else {
        return 0.0;
    };
    let mut sum = Sum::new(out);
    sum.add(Cause::BaseOutput, f64::from(run.level) * output.amount);
    if defs.economy.harvest.crops.contains(&good) {
        sum.scale(Cause::Harvest, run.harvest);
    }
    scale_by_run(&mut sum, defs, run);
    if skill > 0.0 {
        sum.scale(Cause::Corporate(Corporate::Specialization), 1.0 + skill);
    }
    sum.total()
}

/// From what the levels of a building would do to what they did.
pub(crate) fn scale_by_run(sum: &mut Sum, defs: &Defs, run: &Run) {
    sum.scale(Cause::Throughput, throughput(defs, run.level));
    sum.scale(Cause::Staffing, run.staffing);
    sum.scale(Cause::InputFill, run.input_fill);
    sum.scale(Cause::EquipmentCondition, run.equipment_factor);
}

/// Larger buildings get more out of each level.
pub(crate) fn throughput(defs: &Defs, level: u32) -> f64 {
    let rules = &defs.economy.industry;
    let extra_levels = f64::from(level.saturating_sub(1));
    1.0 + (rules.throughput_per_level * extra_levels).min(rules.throughput_bonus_max)
}

/// Levels' worth of work: inputs are used in proportion to it.
pub(crate) fn activity(defs: &Defs, run: &Run) -> f64 {
    f64::from(run.level)
        * throughput(defs, run.level)
        * run.staffing
        * run.input_fill
        * run.equipment_factor
}

/// Levels' worth of work when nothing is missing.
pub(super) fn full_activity(state: &State, defs: &Defs, building: BuildingId) -> f64 {
    let level = state.buildings.level[building];
    f64::from(level) * throughput(defs, level)
}

/// The share of its jobs a building has work for: enough inputs to process, and room to
/// store what it makes.
pub(super) fn usable_staffing(state: &State, defs: &Defs, building: BuildingId) -> f64 {
    let method = &defs.methods[state.buildings.method[building]];
    let full = full_activity(state, defs, building);
    let supplied = method
        .inputs
        .iter()
        .map(|input| state.buildings.inputs[building][input.good] / (input.amount * full));
    let storage = full * defs.economy.industry.storage_weeks;
    let room = method
        .outputs
        .iter()
        .map(|out| 1.0 - state.buildings.outputs[building][out.good] / (out.amount * storage));
    supplied.chain(room).fold(1.0, f64::min).max(0.0)
}
