//! The operator's targets for how a campaign on Earth opens (issue #81, ADR-091): a calm January,
//! works that keep their staff, arms for the armies, and bondage that outlasts the first years.

use defs::{CountryId, Defs, GoodId};
use sim::World;

use crate::earth_targets::GREAT_POWERS;
use crate::livings::living_targets::Sums;

/// The most unrest on 1 February of the first year in the country of the player.
const UNREST: f64 = 0.05;
/// The most points of its standard of living that a country may lose in a week of the first two
/// months.
const WEEKLY_FALL: f64 = 1.0;
/// The least of the share in industry of the first year that is left in the last one.
const INDUSTRY_KEPT: f64 = 0.90;
/// The least that armies and fleets get of the arms they need.
const ARMS: f64 = 0.90;
/// The most laws on serfdom and slavery that end within three years.
const LAWS_ENDED: usize = 6;

pub struct Opening {
    countries: Vec<CountryId>,
    arms: GoodId,
    bound: usize,
    /// By country and year.
    lives: Vec<Vec<Sums>>,
    /// Of last week.
    standards: Vec<Option<f64>>,
    arms_needed: f64,
    arms_used: f64,
    missed: Vec<String>,
}

impl Opening {
    pub fn new(world: &World, countries: &[CountryId], years: u16) -> Self {
        let goods = &world.defs().goods;
        let arms = goods
            .ids()
            .find(|good| goods[*good].key == "arms_munitions");
        Self {
            countries: countries.to_vec(),
            arms: arms.expect("Earth has it"),
            bound: in_bondage(world),
            lives: vec![vec![Sums::default(); years.into()]; countries.len()],
            standards: vec![None; countries.len()],
            arms_needed: 0.0,
            arms_used: 0.0,
            missed: Vec::new(),
        }
    }

    pub fn day_passed(&mut self, world: &World) {
        let state = world.state();
        for day in state.forces.formations.last_day.iter().flatten() {
            self.arms_needed += day.needed[self.arms];
            self.arms_used += day.used[self.arms];
        }
        let (year, month, day) = <(i32, u8, u8)>::from(state.date);
        if (year, month, day) == (1836, 2, 1) {
            self.check_unrest(world);
        }
        if !state.days_elapsed.is_multiple_of(7) {
            return;
        }
        if (year, month) <= (1836, 2) {
            self.check_standards(world);
        }
        for (lives, country) in self.lives.iter_mut().zip(&self.countries) {
            if let Some(sums) = lives.get_mut((year - 1836) as usize) {
                sums.add_week(world, *country);
            }
        }
    }

    /// In the top bar of whoever plays. Serfdom and slavery alone upset more people than this in
    /// Austria, Russia, and the United States, from the first day on.
    fn check_unrest(&mut self, world: &World) {
        let player = world.defs().scenario.player.expect("Earth has a player");
        let unrest = world.explain_unrest(player, None);
        if unrest > UNREST {
            let key = key(world.defs(), player);
            self.missed
                .push(format!("{key}: unrest {unrest:.3} on 1 February"));
        }
    }

    fn check_standards(&mut self, world: &World) {
        for (country, last) in self.countries.iter().zip(&mut self.standards) {
            let now = world.explain_average_standard_of_living(*country, None);
            let fall = last.replace(now).map_or(0.0, |last| last - now);
            if fall > WEEKLY_FALL {
                let (key, date) = (key(world.defs(), *country), world.state().date);
                self.missed
                    .push(format!("{key}: living standard {fall:.2} lower on {date}"));
            }
        }
    }

    /// After the last day.
    pub fn assert_targets(mut self, world: &World, seed: u64) {
        for (slot, lives) in self.lives.iter().enumerate() {
            let industry: Vec<f64> = lives.iter().map(|sums| sums.figures().industry).collect();
            let kept = industry[industry.len() - 1] / industry[0];
            let name = GREAT_POWERS[slot].0;
            println!("seed {seed} {name:14}: industry {industry:.3?} kept={kept:.2}");
            if kept < INDUSTRY_KEPT {
                self.missed
                    .push(format!("{name}: {kept:.2} of its industry left"));
            }
        }
        let arms = self.arms_used / self.arms_needed;
        let ended = self.bound.saturating_sub(in_bondage(world));
        println!(
            "seed {seed}: arms {arms:.3}, {ended} of {} laws ended",
            self.bound
        );
        if arms < ARMS {
            self.missed.push(format!("{arms:.3} of the arms received"));
        }
        if ended > LAWS_ENDED {
            self.missed.push(format!("{ended} laws on bondage ended"));
        }
        assert!(self.missed.is_empty(), "seed {seed}: {:#?}", self.missed);
    }
}

fn key(defs: &Defs, country: CountryId) -> &str {
    &defs.scenario.countries[country].key
}

/// Serfdom and slavery that are still the law, one for each country and kind.
fn in_bondage(world: &World) -> usize {
    let (laws, defs) = (&world.state().countries.laws, world.defs());
    let laws = laws.iter().flat_map(|laws| laws.each());
    let bondage = laws.filter(|law| defs.governance.laws[*law].effect.is_bondage());
    bondage.count()
}
