//! The operator's targets for what people live on and how well until 1914 (issue #81, ADR-091): each
//! country has to meet its own on average over all seeds, with Britain, France, and Prussia idle in
//! turn. The campaigns are those of `budgets`.

#[path = "../common/living_targets.rs"]
pub mod living_targets;

use defs::{CountryId, Date};
use living_targets::{people, Course, Figures, Sums, PERIODS, TARGETS};
use sim::World;

use crate::budgets;

/// Of each country in the order of the targets.
pub type Courses = [Course; 3];

/// Takes note of a campaign while it runs.
pub struct Watch {
    countries: [CountryId; 3],
    people_at_start: [f64; 3],
    /// The first and the last period, by country.
    sums: [[Sums; 3]; 2],
}

impl Watch {
    pub fn new(world: &World) -> Self {
        let all = &world.defs().scenario.countries;
        let countries = TARGETS.map(|targets| {
            let found = all.ids().find(|id| all[*id].key == targets.country);
            found.expect("the scenario has it")
        });
        Self {
            countries,
            people_at_start: countries.map(|country| people(world.state(), country)),
            sums: Default::default(),
        }
    }

    pub fn add_week(&mut self, world: &World) {
        let year = <(i32, u8, u8)>::from(world.state().date).0;
        let period = match year {
            year if year < PERIODS[1] => 0,
            year if year >= PERIODS[PERIODS.len() - 2] => 1,
            _ => return,
        };
        for (sums, country) in self.sums[period].iter_mut().zip(self.countries) {
            sums.add_week(world, country);
        }
    }

    pub fn finish(&self, world: &World) -> Courses {
        let end = Date::new(PERIODS[PERIODS.len() - 1], 1, 1);
        assert_eq!(Some(world.state().date), end, "a whole campaign");
        [0, 1, 2].map(|place| Course {
            first: self.sums[0][place].figures(),
            last: self.sums[1][place].figures(),
            growth: people(world.state(), self.countries[place]) / self.people_at_start[place],
        })
    }
}

/// The average over all seeds meets every target.
pub fn check_all() {
    let mut failed = Vec::new();
    for played in budgets::PLAYED.iter().filter(|played| **played != "nobody") {
        for (place, targets) in TARGETS.iter().enumerate() {
            let courses =
                (0..budgets::SEEDS).map(|seed| budgets::campaign(played, seed).courses[place]);
            let average = average(&courses.collect::<Vec<_>>());
            println!("idle {played}, {}: {average:?}", targets.country);
            let loses = targets.country == *played && *played != "britain";
            let missed = targets.missed(&average, loses).into_iter();
            failed.extend(missed.map(|what| format!("idle {played}: {what}")));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

fn average(courses: &[Course]) -> Course {
    let of = |figure: &dyn Fn(&Course) -> f64| {
        courses.iter().map(figure).sum::<f64>() / courses.len() as f64
    };
    let figures = |period: fn(&Course) -> &Figures| Figures {
        land: of(&|course| period(course).land),
        industry: of(&|course| period(course).industry),
        transport: of(&|course| period(course).transport),
        without_living: of(&|course| period(course).without_living),
        living_standard: of(&|course| period(course).living_standard),
        people: of(&|course| period(course).people),
    };
    Course {
        first: figures(|course| &course.first),
        last: figures(|course| &course.last),
        growth: of(&|course| course.growth),
    }
}
