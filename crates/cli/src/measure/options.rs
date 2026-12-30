//! Arguments of `cli --measure`.

use std::ffi::OsString;
use std::num::NonZeroUsize;
use std::ops::RangeInclusive;
use std::path::PathBuf;

use defs::Date;

use crate::args::{number, ArgsError};

#[derive(Debug, PartialEq)]
pub struct Options {
    pub data: PathBuf,
    /// Countries whose player does nothing. Empty for the one that the scenario names.
    pub played: Vec<String>,
    pub years: u16,
    pub seeds: RangeInclusive<u64>,
    pub set: Vec<Override>,
    /// Milliseconds from which on a day is listed as slow.
    pub slow_ms: Option<u32>,
    pub save: Option<SaveOn>,
    pub jobs: Option<NonZeroUsize>,
}

/// One value of the rules, like `ai.statecraft.risk_of_war=20`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Override {
    pub path: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveOn {
    pub date: Date,
    pub dir: PathBuf,
}

pub fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Options, ArgsError> {
    const ONCE: [&str; 7] = [
        "--data",
        "--years",
        "--seeds",
        "--slow-ms",
        "--save-on",
        "--save-dir",
        "--jobs",
    ];
    const MANY: [&str; 2] = ["--play", "--set"];
    let mut once: [Option<OsString>; ONCE.len()] = Default::default();
    let mut many: [Vec<String>; MANY.len()] = Default::default();
    while let Some(arg) = args.next() {
        let place = |names: &[&str]| names.iter().position(|name| arg == *name);
        if let Some(index) = place(&MANY) {
            let value = args.next().ok_or(ArgsError::MissingValue(MANY[index]))?;
            many[index].push(value.to_string_lossy().into_owned());
        } else if let Some(index) = place(&ONCE) {
            let value = args.next().ok_or(ArgsError::MissingValue(ONCE[index]))?;
            if once[index].replace(value).is_some() {
                return Err(ArgsError::Repeated(ONCE[index]));
            }
        } else {
            return Err(ArgsError::Unknown(arg.to_string_lossy().into_owned()));
        }
    }
    let [data, years, seeds, slow_ms, save_on, save_dir, jobs] = once;
    let [played, set] = many;
    let (Some(years), Some(seeds)) = (years, seeds) else {
        return Err(ArgsError::MeasureNeeds);
    };
    let save = match (save_on, save_dir) {
        (Some(date), Some(dir)) => Some(SaveOn {
            date: read("--save-on", "a date like 1870-01-01", &date, date_of)?,
            dir: dir.into(),
        }),
        (None, None) => None,
        _ => return Err(ArgsError::SaveNeedsBoth),
    };
    let set = set.iter().map(|text| {
        let read = || text.split_once('=').filter(|(path, _)| path.contains('.'));
        let (path, value) = read().ok_or_else(|| {
            let wanted = "something like ai.statecraft.risk_of_war=20";
            ArgsError::BadValue("--set", wanted, text.clone())
        })?;
        Ok(Override {
            path: path.to_owned(),
            value: value.to_owned(),
        })
    });
    Ok(Options {
        data: data.map_or_else(|| "data".into(), PathBuf::from),
        played,
        years: number("--years", &years)?,
        seeds: read("--seeds", "a seed or a range like 0-59", &seeds, seeds_of)?,
        set: set.collect::<Result<_, _>>()?,
        slow_ms: slow_ms.map(|ms| number("--slow-ms", &ms)).transpose()?,
        save,
        jobs: jobs.map(|jobs| number("--jobs", &jobs)).transpose()?,
    })
}

fn read<T>(
    name: &'static str,
    wanted: &'static str,
    value: &OsString,
    parse: impl Fn(&str) -> Option<T>,
) -> Result<T, ArgsError> {
    let text = value.to_string_lossy();
    parse(&text).ok_or_else(|| ArgsError::BadValue(name, wanted, text.into_owned()))
}

fn seeds_of(text: &str) -> Option<RangeInclusive<u64>> {
    let (first, last) = text.split_once('-').unwrap_or((text, text));
    let seeds = first.parse().ok()?..=last.parse().ok()?;
    (!seeds.is_empty()).then_some(seeds)
}

fn date_of(text: &str) -> Option<Date> {
    let mut parts = text.split('-');
    let year = parts.next()?.parse().ok()?;
    let month = parts.next()?.parse().ok()?;
    let day = parts.next()?.parse().ok()?;
    let date = Date::new(year, month, day);
    date.filter(|_| parts.next().is_none())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_line(line: &str) -> Result<Options, ArgsError> {
        parse(line.split_whitespace().map(OsString::from))
    }

    #[test]
    fn a_full_line_is_understood() {
        let line = "--data small --years 78 --seeds 0-59 --play britain --play nobody \
                    --set ai.statecraft.risk_of_war=20 --slow-ms 100 --save-on 1870-02-01 \
                    --save-dir saves --jobs 2";
        let expected = Options {
            data: "small".into(),
            played: vec!["britain".into(), "nobody".into()],
            years: 78,
            seeds: 0..=59,
            set: vec![Override {
                path: "ai.statecraft.risk_of_war".into(),
                value: "20".into(),
            }],
            slow_ms: Some(100),
            save: Some(SaveOn {
                date: Date::new(1870, 2, 1).expect("it exists"),
                dir: "saves".into(),
            }),
            jobs: NonZeroUsize::new(2),
        };
        assert_eq!(parse_line(line), Ok(expected));
        let single = parse_line("--years 1 --seeds 7").expect("one seed is enough");
        assert_eq!(single.seeds, 7..=7);
    }

    #[test]
    fn what_cannot_be_measured_is_refused() {
        for (line, words) in [
            ("--years 1", "--seeds"),
            ("--years 1 --seeds 9-3", "not `9-3`"),
            ("--years 1 --seeds 1 --jobs 0", "`--jobs`"),
            ("--years 1 --seeds 1 --set ai", "not `ai`"),
            ("--years 1 --seeds 1 --save-on 1836-06-01", "--save-dir"),
            (
                "--years 1 --seeds 1 --save-dir x --save-on 1837-02-29",
                "not `1837-02-29`",
            ),
            ("--years 1 --seeds 1 --seed 2", "`--seed`"),
        ] {
            let error = parse_line(line).expect_err(line).to_string();
            assert!(error.contains(words), "{line}: {error}");
        }
    }
}
