//! What has to hold in every week of every campaign.

use std::sync::Arc;

use defs::{CountryId, Defs, GoodId, Id, IdVec, LinkId, NodeId, PopId};
use sim::{Bank, State, World};

/// ADR-006: the target price stays between 25% and 175% of the normal price, and so does the price.
const PRICES: [f64; 2] = [0.25, 1.75];
/// Normal prices move by at most 3.6% a month (ADR-063: 3% of a gap of at most 1.75 / 0.8 - 1), and
/// prices follow halfway in every week.
const LAG: f64 = 1.04;
/// Pounds that adding up in another order may make of a sum of some millions.
const ROUNDING: f64 = 1e-3;

pub struct Watch {
    defs: Arc<Defs>,
    /// In all treasuries and purses on the first day. Only banks create any (ADR-063).
    coin: f64,
    people: f64,
}

type Check = Result<(), String>;

impl Watch {
    pub fn new(world: &World) -> Self {
        Self {
            defs: Arc::clone(world.defs()),
            coin: coin(world.state()),
            people: world.state().pops.size.iter().sum(),
        }
    }

    pub fn check(&self, state: &State) -> Check {
        self.prices(state)?;
        self.people(state)?;
        self.purses(state)?;
        shares(state)?;
        // By far the slowest. What is not finite stays in the state, or spreads.
        if state.days_elapsed.is_multiple_of(28) || state.date.is_new_year() {
            finite(state)?;
        }
        Ok(())
    }

    fn prices(&self, state: &State) -> Check {
        // A node that changes hands gets the price level of its new country at once, and one that
        // nobody rules has the mean of all.
        let levels = || state.countries.bank.iter().map(|bank| bank.level);
        let lowest = levels().fold(f64::INFINITY, f64::min) * PRICES[0] / LAG;
        let highest = levels().fold(0.0, f64::max) * PRICES[1] * LAG;
        for node in state.nodes.market.ids() {
            let market = &state.nodes.market[node];
            for good in self.defs.goods.ids() {
                let share = market.price[good] / self.defs.goods[good].base_price;
                // Also false for NaN, like every check here.
                require((lowest..=highest).contains(&share), || {
                    format!("the price of {good:?} at {node:?} is {share} of its base")
                })?;
            }
        }
        Ok(())
    }

    /// Births and deaths of a month are fixed shares, and hunger adds the most when nobody has
    /// anything to eat. No sum of people can leave that corridor.
    fn people(&self, state: &State) -> Check {
        within("the size", &state.pops.size, 0.0..=f64::MAX)?;
        let rules = &self.defs.economy.population;
        let best = (rules.births_per_year - rules.deaths_per_year) / 12.0;
        let worst = best - rules.hunger_deaths_per_year / 12.0;
        let months = state.date.months() - self.defs.scenario.start.months();
        let [least, most] = [worst, best].map(|rate| self.people * (1.0 + rate).powi(months));
        let people: f64 = state.pops.size.iter().sum();
        require((least..=most).contains(&people), || {
            format!("{people} people are not between {least} and {most}")
        })
    }

    fn purses(&self, state: &State) -> Check {
        within("the savings", &state.pops.wealth, 0.0..=f64::MAX)?;
        within("the cash", &state.buildings.cash, 0.0..=f64::MAX)?;
        within("the cash", &state.companies.cash, 0.0..=f64::MAX)?;
        let change = coin(state) - self.coin;
        require(change.abs() < ROUNDING, || {
            format!("{change} pounds came from nowhere")
        })?;
        // A state has no credit but what it sells bonds for (ADR-062). Spending all of it may leave
        // a rounding trace.
        within(
            "the treasury",
            &state.countries.treasury,
            -ROUNDING..=f64::MAX,
        )?;
        let notes = state.countries.bank.iter().map(notes);
        require(notes.clone().all(|notes| notes >= 0.0), || {
            format!("banks lent {:?}", notes.collect::<Vec<_>>())
        })
    }
}

/// Everything that is a part of a whole.
fn shares(state: &State) -> Check {
    let formations = &state.forces.formations;
    within("the readiness", &formations.readiness, 0.0..=1.0)?;
    within("the strength", &formations.strength, 0.0..=1.0)?;
    within("the open share", &state.links.open, 0.0..=1.0)?;
    within("the harvest", &state.nodes.harvest, 0.0..=2.0)
}

/// Every number in the state is written out with it, so none can be forgotten here.
fn finite(state: &State) -> Check {
    let text = format!("{state:?}");
    let is_bad = |word: &str| matches!(word, "NaN" | "inf");
    let mut words = text.split(|c: char| !c.is_alphanumeric() && c != '_');
    let Some(bad) = words.find(|word| is_bad(word)) else {
        return Ok(());
    };
    let before = &text[..bad.as_ptr() as usize - text.as_ptr() as usize];
    let start = before.len().saturating_sub(200);
    Err(format!("a number is {bad}: ...{}{bad}", &before[start..]))
}

fn within<I: Id + std::fmt::Debug>(
    what: &str,
    column: &IdVec<I, f64>,
    bounds: std::ops::RangeInclusive<f64>,
) -> Check {
    let outside = column.ids().find(|id| !bounds.contains(&column[*id]));
    match outside {
        None => Ok(()),
        Some(id) => Err(format!(
            "{what} of {id:?} is {}, not in {bounds:?}",
            column[id]
        )),
    }
}

fn require(holds: bool, problem: impl FnOnce() -> String) -> Check {
    if holds {
        Ok(())
    } else {
        Err(problem())
    }
}

fn notes(bank: &Bank) -> f64 {
    bank.notes_before + bank.notes_issued
}

/// Pounds in all treasuries and purses that no bank created.
fn coin(state: &State) -> f64 {
    let treasuries = state.countries.treasury.iter();
    let purses = state.buildings.cash.iter().chain(state.pops.wealth.iter());
    let projects = state.nodes.projects.iter().flatten();
    let owners = projects.filter_map(|project| project.purse.as_ref());
    let companies = state.companies.cash.iter();
    let money: f64 = treasuries
        .chain(purses)
        .chain(owners)
        .chain(companies)
        .sum();
    money - state.countries.bank.iter().map(notes).sum::<f64>()
}

/// A change to the state, and words from the complaint about it.
type Fault = (fn(&mut State), &'static str);

#[test]
fn whatever_goes_wrong_is_noticed() {
    let defs = Arc::clone(&crate::CHANNEL_1836);
    let mut world = World::new(defs, 0);
    let watch = Watch::new(&world);
    // The first day on which every number is looked at.
    for _ in 0..28 {
        world.tick_day();
    }
    assert_eq!(watch.check(world.state()), Ok(()));
    let faults: [Fault; 10] = [
        (
            |s| s.nodes.market[NodeId(3)].price[GoodId(1)] = f64::NAN,
            "the price of GoodId(1) at NodeId(3)",
        ),
        (
            |s| s.nodes.market[NodeId(0)].price[GoodId(0)] *= 100.0,
            "the price of GoodId(0) at NodeId(0)",
        ),
        (|s| s.pops.size[PopId(5)] = f64::NAN, "the size of PopId(5)"),
        (
            |s| s.pops.size.iter_mut().for_each(|size| *size *= 0.5),
            "people are not between",
        ),
        (
            |s| s.pops.size.iter_mut().for_each(|size| *size *= 2.0),
            "people are not between",
        ),
        (
            |s| s.countries.treasury[CountryId(0)] += 1.0,
            "came from nowhere",
        ),
        (
            |s| {
                s.countries.treasury[CountryId(1)] -= 1e7;
                s.pops.wealth[PopId(0)] += 1e7;
            },
            "the treasury of CountryId(1)",
        ),
        (
            |s| s.countries.bank[CountryId(0)].notes_issued += 1.0,
            "came from nowhere",
        ),
        (
            |s| s.links.open[LinkId(2)] = -0.1,
            "the open share of LinkId(2)",
        ),
        // Nothing asks for the wages in particular.
        (|s| s.pops.wage[PopId(1)] = f64::INFINITY, "a number is inf"),
    ];
    for (spoil, complaint) in faults {
        let mut state = world.state().clone();
        spoil(&mut state);
        let found = watch.check(&state).expect_err(complaint);
        assert!(found.contains(complaint), "{found}");
    }
}
