//! Who works where, what everyone else lives on, and who has nothing.

use defs::{BuildingId, Cause, Defs, Livelihood, PopId, ProfessionId, Term};

use super::census::sum_by_node;
use super::labor::workers;
use super::land;
use super::livings::is_owner;
use crate::explain::Sum;
use crate::state::State;

/// People at work in a building in its last weekly production, by profession.
pub(crate) fn explain_workers(
    state: &State,
    defs: &Defs,
    building: BuildingId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut sum = Sum::new(out);
    for (profession, people) in staff_at_work(state, defs, building) {
        sum.add(Cause::Staff(profession), people);
    }
    sum.total()
}

fn staff_at_work<'a>(
    state: &'a State,
    defs: &'a Defs,
    building: BuildingId,
) -> impl Iterator<Item = (ProfessionId, f64)> + 'a {
    let run = state.buildings.last_run[building].iter();
    run.flat_map(|run| {
        let staff = defs.methods[run.method].workforce.iter();
        staff.map(|staff| {
            let jobs = f64::from(staff.workers) * f64::from(run.level);
            (staff.profession, jobs * run.staffing)
        })
    })
}

/// Share of a pop's workforce that had nothing to live on last week. `local` are all buildings at its
/// node, and `neighbors` all pops there.
pub(crate) fn explain_unemployment(
    state: &State,
    defs: &Defs,
    pop: PopId,
    local: impl Iterator<Item = BuildingId>,
    neighbors: impl Iterator<Item = PopId>,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let profession = state.pops.profession[pop];
    // Free and enslaved people of one trade fill the same jobs, everywhere in the same proportion.
    let pops = &state.pops;
    let of_trade = neighbors.filter(|other| pops.profession[*other] == profession);
    let of_trade: f64 = of_trade.map(|other| pops.employed[other]).sum();
    let part = if of_trade > 0.0 {
        pops.employed[pop] / of_trade
    } else {
        0.0
    };
    let mut hired = Vec::new();
    for building in local {
        let staff = staff_at_work(state, defs, building);
        let ours = staff.filter(|(p, people)| *p == profession && *people > 0.0);
        hired.extend(ours.map(|(_, people)| (building, people * part)));
    }
    // A pop may have shrunk since it was hired.
    let at_work: f64 = hired.iter().map(|(_, people)| people).sum();
    let others = state.pops.livings[pop].total();
    let workforce = workers(state, defs, pop).max(at_work + others);
    let mut sum = Sum::new(out);
    if workforce > 0.0 {
        sum.add(Cause::Whole, 1.0);
        for (building, people) in hired {
            sum.add(Cause::Building(building), -people / workforce);
        }
        for living in Livelihood::ALL {
            let people = match living {
                // Named one by one above.
                Livelihood::Job => 0.0,
                Livelihood::Property if is_owner(state, defs, pop) => workforce - at_work,
                Livelihood::Slavery if state.pops.enslaved[pop] => workforce - at_work,
                other => living_by(state, defs, pop, other),
            };
            if people > 0.0 {
                sum.add(Cause::Living(living), -people / workforce);
            }
        }
    }
    sum.total()
}

/// Workers of a pop with one kind of living last week. Owners need none but their property, and
/// enslaved people have none but their keep, wherever they work.
fn living_by(state: &State, defs: &Defs, pop: PopId, living: Livelihood) -> f64 {
    let livings = &state.pops.livings[pop];
    let hired = state.pops.employed[pop];
    if state.pops.enslaved[pop] {
        return match living {
            Livelihood::Slavery => workers(state, defs, pop),
            _ => 0.0,
        };
    }
    match living {
        Livelihood::Job => hired,
        Livelihood::Office => livings.office + livings.school,
        Livelihood::Army => livings.army,
        Livelihood::Service => livings.service,
        Livelihood::Transport => livings.transport,
        Livelihood::Building => livings.building,
        Livelihood::Land | Livelihood::Rented | Livelihood::Serfdom => {
            if land::living(state, defs, state.pops.node[pop]) == living {
                livings.land
            } else {
                0.0
            }
        }
        Livelihood::Slavery => 0.0,
        Livelihood::Property if is_owner(state, defs, pop) => {
            (workers(state, defs, pop) - hired).max(0.0)
        }
        Livelihood::Property => 0.0,
    }
}

/// Share of a country's workforce with one kind of living last week, by node.
pub(crate) fn explain_living(
    state: &State,
    defs: &Defs,
    citizens: &[PopId],
    living: Livelihood,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let citizens = || citizens.iter().copied();
    let workforce = sum_by_node(state, citizens(), None, 1.0, |pop| {
        workers(state, defs, pop)
    });
    sum_by_node(state, citizens(), out, workforce, |pop| {
        living_by(state, defs, pop, living)
    })
}

/// Share of a country's workforce that found no job last week, from the `unemployment` of each of
/// its citizens.
pub(crate) fn explain_national_unemployment(
    state: &State,
    defs: &Defs,
    citizens: &[PopId],
    unemployment: impl Fn(PopId) -> f64,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let workers = |pop| workers(state, defs, pop);
    let workforce = sum_by_node(state, citizens.iter().copied(), None, 1.0, workers);
    sum_by_node(state, citizens.iter().copied(), out, workforce, |pop| {
        workers(pop) * unemployment(pop)
    })
}
