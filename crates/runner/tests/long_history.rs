//! How much a long campaign remembers: slots over 78 years of the shipped slice run in `full-size`,
//! and memory for a world of full size (ADR-071) runs in `perf-runner`.
//!
//! `cargo test --profile qa -p runner --test long_history -- --nocapture`
//! `cargo test --profile qa -p runner --test long_history -- --ignored --nocapture`

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use defs::{
    load_defs, Batch, BuildingId, CountryId, Date, Demand, Figures, GoodId, History, IgId, Measure,
    NodeId, PopId, Posting, TickSpeed,
};
use runner::Projector;
use sim::World;

const BRITAIN: CountryId = CountryId(0);
const WEEKS: usize = 52;
const QUARTERS: usize = 36;

/// Counts what each thread holds, so tests beside this one do not matter.
struct Counting;

thread_local! {
    static HELD: Cell<isize> = const { Cell::new(0) };
}

fn count(bytes: isize) {
    // Memory that a thread frees while it ends is not counted.
    let _thread_is_ending = HELD.try_with(|held| held.set(held.get() + bytes));
}

// SAFETY: `System` does all the work, and counting neither allocates nor panics.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count(layout.size() as isize);
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, memory: *mut u8, layout: Layout) {
        count(-(layout.size() as isize));
        System.dealloc(memory, layout);
    }
}

#[global_allocator]
static MEMORY: Counting = Counting;

#[test]
fn seventy_eight_years_stay_within_their_slots_and_lose_no_week_of_the_last_ten_years() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/north_atlantic");
    let defs = Arc::new(load_defs(&dir).expect("data/ is valid"));
    let end = defs.scenario.start.plus_years(78);
    let mut world = World::new(defs, 42);
    let mut projector = Projector::default();
    let (mut taxes, mut treasury) = (Vec::new(), Vec::new());
    let mut history = Arc::default();
    while world.state().date < end {
        world.tick_day();
        projector.day_passed(&world);
        let state = world.state();
        if state.days_elapsed % 7 != 6 {
            continue;
        }
        taxes.push(state.countries.ledger[BRITAIN].posted[Posting::IncomeTax as usize]);
        treasury.push(state.countries.treasury[BRITAIN]);
        history = projector.snapshot(&world, TickSpeed::X1, None).history;
        let slots = (history.weeks().count(), history.quarters().count());
        let older = taxes.len().saturating_sub(WEEKS);
        let expected = (taxes.len().min(WEEKS), older.div_ceil(13).min(QUARTERS));
        assert_eq!(slots, expected, "{}", state.date);
    }
    // 78 years, 19 of them leap years, are 28,489 days, and the campaign goes on to the next.
    assert_eq!(taxes.len(), 28_490 / 7);

    let near = |found: Option<f64>, expected: f64| {
        assert!(found.is_some_and(|found| (found - expected).abs() < 0.01));
    };
    let income_tax = Measure::WeekPosted(BRITAIN, Posting::IncomeTax);
    let mut next = history.quarters().next().map(|quarter| quarter.first);
    for quarter in history.quarters() {
        assert_eq!(Some(quarter.first), next, "no week is missing");
        next = Some(quarter.last + 1);
        let last = quarter.last as usize;
        let paid = &taxes[quarter.first as usize..=last];
        near(quarter.value(income_tax), paid.iter().sum());
        near(quarter.value(Measure::Treasury(BRITAIN)), treasury[last]);
    }
    assert_eq!(history.weeks().next().map(|week| week.number), next);
}

const NODES: u32 = 2_500;
const GOODS: u16 = 50;
const COUNTRIES: u16 = 56;
const POPS: u32 = 18_500;
const BUILDINGS: u32 = 6_900;
/// Measures of kinds in which none comes or goes: six of markets, tariffs, and 80 nodes that each
/// country could demand of each other.
const LASTING: usize = 6 * 2_500 * 50 + 56 * 56 * 50 + 56 * 56 * 80;
/// Measures of kinds that change every week: eight for each pop, and four for each building.
const CHANGING: usize = 8 * 18_500 + 4 * 6_900;
/// A list of each kind for the slot, how it is shared, and what is gone before its quarter is over.
const REST: usize = 1_000_000;

fn of_pop(pop: PopId) -> [Measure; 8] {
    [
        Measure::PopSize(pop),
        Measure::Wealth(pop),
        Measure::StandardOfLiving(pop),
        Measure::Wage(pop),
        Measure::Unemployment(pop),
        Measure::Support(pop, IgId(0)),
        Measure::Support(pop, IgId(1)),
        Measure::RealWage(pop),
    ]
}

fn of_building(building: BuildingId) -> [Measure; 4] {
    [
        Measure::BuildingLevel(building),
        Measure::Output(building, GoodId(0)),
        Measure::Workers(building),
        Measure::EquipmentCondition(building),
    ]
}

/// Each with the value 1.
fn figures_of(measures: &BTreeSet<Measure>) -> Figures {
    let measures: Vec<_> = measures.iter().copied().collect();
    let mut batch = Batch::default();
    for _ in &measures {
        batch.push(|_| 1.0);
    }
    Figures::new(&measures, vec![batch])
}

/// As many measures as the shipped Earth has, and its largest kinds.
fn measures_of_full_size() -> BTreeSet<Measure> {
    let mut all = Vec::new();
    let of_markets = [
        Measure::Price,
        Measure::PriceOverNormal,
        Measure::Supply,
        Measure::Demand,
        Measure::Stock,
        Measure::NetFlow,
    ];
    let goods = || (0..GOODS).map(GoodId);
    for node in (0..NODES).map(NodeId) {
        for kind in of_markets {
            all.extend(goods().map(|good| kind(node, good)));
        }
    }
    let countries = || (0..COUNTRIES).map(CountryId);
    for (country, target) in countries().flat_map(|a| countries().map(move |b| (a, b))) {
        all.extend(goods().map(|good| Measure::TariffRate {
            importer: country,
            partner: target,
            good,
        }));
        all.extend((0..80).map(|node| Measure::DemandCost {
            country,
            target,
            demand: Demand::Cession(NodeId(node)),
        }));
    }
    all.extend((0..POPS).map(PopId).flat_map(of_pop));
    all.extend((0..BUILDINGS).map(BuildingId).flat_map(of_building));
    all.into_iter().collect()
}

/// In every week, one pop and one building make way for new ones: more than on the shipped Earth,
/// where most weeks of the first half year change some kinds, and few change those of people.
#[test]
#[ignore = "perf: the stage `perf-runner` of the perf tier runs it"]
fn ten_years_of_a_world_of_full_size_fit_into_the_memory_worked_out_by_hand() {
    let mut all = measures_of_full_size();
    let count = LASTING + CHANGING;
    assert_eq!(all.len(), count);
    // 8 bytes for a number of a week, 9 for one of a quarter, and 16 for a measure: each is listed
    // once, and those of the changing kinds again in every slot.
    let values = count * (WEEKS * 8 + QUARTERS * 9);
    let measures = 16 * (count + (WEEKS + QUARTERS) * CHANGING);
    let bound = values + measures + REST;
    // The same with a pencil: 986,627,200 + 268,577,280 + 1,000,000.
    assert_eq!(bound, 1_256_204_480);

    let mut history = History::default();
    let (mut held, mut most) = (0, 0);
    // Until it is full, and for as long again as a quarter takes.
    for week in 0..(WEEKS + 13 * QUARTERS + 13) as u32 {
        for gone in of_pop(PopId(week))
            .iter()
            .chain(&of_building(BuildingId(week)))
        {
            all.remove(gone);
        }
        let (pop, building) = (PopId(POPS + week), BuildingId(BUILDINGS + week));
        let new = of_pop(pop).into_iter().chain(of_building(building));
        all.extend(new);
        let before = HELD.get();
        // The figures are gone again at the end, and the history may keep their lists of measures.
        history = history.with_week(week.into(), Date::CAMPAIGN_START, &figures_of(&all));
        held += HELD.get() - before;
        most = most.max(held);
    }
    println!("ten years take {most} bytes of at most {bound}");
    assert!(most as usize <= bound, "{most} of {bound}");
}
