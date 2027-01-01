use super::*;
use crate::{Batch, BuildingId, CountryId, GoodId, Measure, NodeId};

const MADE: Measure = Measure::Output(BuildingId(0), GoodId(0));
const NET: Measure = Measure::WeekNet(CountryId(0));
const PRICE: Measure = Measure::Price(NodeId(0), GoodId(0));
const OFFERED: Measure = Measure::Supply(NodeId(0), GoodId(0));
const TREASURY: Measure = Measure::Treasury(CountryId(0));
const OF_YEAR: Measure = Measure::YearNet(CountryId(0));

/// One more week in which each measure has its value.
fn add(history: &mut History, values: &[(Measure, f64)]) {
    let number = history.weeks().last().map_or(0, |week| week.number + 1);
    *history = history.with_week(number, day(number), &figures(values));
}

fn figures(values: &[(Measure, f64)]) -> Figures {
    let mut values = values.to_vec();
    values.sort_by_key(|(measure, _)| *measure);
    let (measures, values): (Vec<_>, Vec<_>) = values.into_iter().unzip();
    let mut batch = Batch::default();
    for value in values {
        batch.push(|_| value);
    }
    Figures::new(&measures, vec![batch])
}

/// The last day of a week.
fn day(week: u64) -> Date {
    (0..7 * week + 6).fold(Date::CAMPAIGN_START, |date, _| date.next_day())
}

/// What `weeks` with these values become once 52 more have followed them.
fn quarters_of(weeks: &[Vec<(Measure, f64)>]) -> Vec<Arc<Quarter>> {
    let mut history = History::default();
    for week in weeks {
        add(&mut history, week);
    }
    for _ in 0..52 {
        add(&mut history, &[]);
    }
    history.quarters.into()
}

#[test]
fn a_quarter_adds_up_flows_averages_prices_and_ends_with_what_there_was() {
    // They add up to 65, so their mean is 5, and the last one is 9.
    let series = [2, 7, 1, 8, 2, 8, 1, 8, 2, 8, 4, 5, 9].map(f64::from);
    let all = [MADE, NET, PRICE, OFFERED, TREASURY, OF_YEAR];
    let weeks = series.map(|value| all.map(|measure| (measure, value)).to_vec());
    let quarters = quarters_of(&weeks);
    assert_eq!(quarters.len(), 1);
    let expected = [
        (MADE, 65.0, 5.0),
        (NET, 65.0, 5.0),
        (PRICE, 5.0, 5.0),
        (OFFERED, 5.0, 5.0),
        (TREASURY, 9.0, 9.0),
        (OF_YEAR, 9.0, 9.0),
    ];
    for (measure, value, typical_week) in expected {
        assert_eq!(quarters[0].value(measure), Some(value), "{measure:?}");
        let typical = quarters[0].typical_week(measure);
        assert_eq!(typical, Some(typical_week), "{measure:?}");
    }
    let quarter = &quarters[0];
    assert_eq!((quarter.first, quarter.last), (0, 12));
    // Thirteen weeks are 91 days: 31 of January, 29 of February, and 31 of March 1836.
    assert_eq!(Some(quarter.first_ends), Date::new(1836, 1, 7));
    assert_eq!(Some(quarter.ends), Date::new(1836, 3, 31));
}

#[test]
fn a_quarter_counts_only_the_weeks_in_which_there_was_something_to_measure() {
    // A building that stands in the fifth and seventh week, at a market that is there throughout.
    let weeks: Vec<_> = (0..13)
        .map(|week| {
            let made = match week {
                4 => Some((MADE, 10.0)),
                6 => Some((MADE, 30.0)),
                _ => None,
            };
            let level = Measure::BuildingLevel(BuildingId(0));
            let staff = Measure::Workers(BuildingId(0));
            let of_building = made.map(|(made, value)| [(made, value), (level, 2.0), (staff, 8.0)]);
            let of_building = of_building.into_iter().flatten();
            of_building.chain([(PRICE, 3.0)]).collect()
        })
        .collect();
    let quarters = quarters_of(&weeks);
    let quarter = &quarters[0];
    assert_eq!(quarter.value(MADE), Some(40.0));
    assert_eq!(quarter.typical_week(MADE), Some(20.0));
    let level = Measure::BuildingLevel(BuildingId(0));
    assert_eq!(quarter.value(level), Some(2.0));
    assert_eq!(quarter.value(Measure::Workers(BuildingId(0))), Some(8.0));
    assert_eq!(quarter.value(PRICE), Some(3.0));
    assert_eq!(quarter.value(TREASURY), None);
}

#[test]
fn weeks_become_quarters_and_quarters_go_exactly_when_there_is_no_more_room() {
    // Weeks recorded, then the first weekly one, the quarters, and the first week of the oldest.
    let expected = [
        (52, 0, 0, None),
        (53, 1, 1, Some(0)),
        // 52 + 13, and one more.
        (65, 13, 1, Some(0)),
        (66, 14, 2, Some(0)),
        // 52 + 36 * 13 is all that fits. The next week opens a quarter, and the oldest one goes.
        (520, 468, 36, Some(0)),
        (521, 469, 36, Some(13)),
        (533, 481, 36, Some(13)),
        (534, 482, 36, Some(26)),
    ];
    let mut history = History::default();
    for recorded in 1..=534 {
        history = history.with_week(recorded - 1, Date::CAMPAIGN_START, &Figures::default());
        // Each week is in one place, and in the order in which they came.
        let quarters = history.quarters().flat_map(|q| q.first..=q.last);
        let held: Vec<_> = quarters.chain(history.weeks().map(|w| w.number)).collect();
        assert!(held.iter().copied().eq(held[0]..recorded));

        let first_week = history.weeks().next().map(|week| week.number);
        let oldest = history.quarters().next().map(|quarter| quarter.first);
        let Some(row) = expected.iter().find(|row| row.0 == recorded) else {
            continue;
        };
        let found = (recorded, first_week, history.quarters().count(), oldest);
        assert_eq!(found, (row.0, Some(row.1), row.2, row.3));
    }
}

#[test]
fn the_latest_quarter_grows_without_changing_what_was_published() {
    let mut history = History::default();
    for week in 0..54 {
        add(&mut history, &[(NET, f64::from(week))]);
    }
    let published = history.clone();
    add(&mut history, &[(NET, 54.0)]);
    let latest = |history: &History| history.quarters().last().and_then(|q| q.value(NET));
    // Weeks 0 and 1, then 0 to 2.
    assert_eq!(latest(&published), Some(1.0));
    assert_eq!(latest(&history), Some(3.0));
}
