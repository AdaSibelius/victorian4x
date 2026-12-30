//! Command-line arguments.

use std::ffi::OsString;
use std::path::PathBuf;

pub const USAGE: &str = "\
usage: cli --years <N> --seed <S> [--data <dir>] [--play <country>] [--record <command_log>]
       cli --replay <command_log> [--data <dir>] [--play <country>]
       cli --measure --years <N> --seeds <A-B> [--data <dir>] [--play <country>]...
           [--set <file.group.value=number>]... [--slow-ms <N>] [--jobs <N>]
           [--save-on <yyyy-mm-dd> --save-dir <dir>]

  --data <dir>            definition files (default: data)
  --play <country>        who waits for commands: a country of the scenario, or nobody. A replay
                          needs the same as the run (default: as the scenario says)
  --years <N>             years to simulate from the scenario start
  --seed <S>              seed of every random event
  --record <command_log>  write the run's command log to this file
  --replay <command_log>  repeat a recorded run and check its final state

  --measure               first argument: run a campaign for each seed and each country given with
                          --play, several at once, and print crises, wars, budgets, missed targets,
                          and slow days as JSON
  --set <path=value>      change a number or switch of the ai, budget, or diplomacy rules, as in
                          ai.statecraft.risk_of_war=20
  --slow-ms <N>           list the days that take this many milliseconds or longer
  --save-on, --save-dir   write a save of every campaign on that day; no file is ever replaced";

#[derive(Debug, PartialEq, Eq)]
pub struct Args {
    pub data: PathBuf,
    pub player: Option<String>,
    pub mode: Mode,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Mode {
    Run {
        years: u16,
        seed: u64,
        record: Option<PathBuf>,
    },
    Replay(PathBuf),
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ArgsError {
    #[error("unknown argument `{0}`")]
    Unknown(String),
    #[error("`{0}` is given twice")]
    Repeated(&'static str),
    #[error("`{0}` needs a value")]
    MissingValue(&'static str),
    #[error("`{0}` needs a whole number in range, not `{1}`")]
    BadNumber(&'static str, String),
    #[error("`{0}` needs {1}, not `{2}`")]
    BadValue(&'static str, &'static str, String),
    #[error("give either --replay, or both --years and --seed")]
    WrongCombination,
    #[error("--measure needs both --years and --seeds")]
    MeasureNeeds,
    #[error("give both --save-on and --save-dir, or neither")]
    SaveNeedsBoth,
}

pub fn parse(args: impl Iterator<Item = OsString>) -> Result<Args, ArgsError> {
    const NAMES: [&str; 6] = [
        "--data", "--play", "--years", "--seed", "--record", "--replay",
    ];
    let mut values: [Option<OsString>; NAMES.len()] = Default::default();
    let mut args = args;
    while let Some(arg) = args.next() {
        let index = NAMES
            .iter()
            .position(|name| arg == *name)
            .ok_or_else(|| ArgsError::Unknown(arg.to_string_lossy().into_owned()))?;
        let value = args.next().ok_or(ArgsError::MissingValue(NAMES[index]))?;
        if values[index].replace(value).is_some() {
            return Err(ArgsError::Repeated(NAMES[index]));
        }
    }
    let [data, player, years, seed, record, replay] = values;
    let mode = match (years, seed, record, replay) {
        (Some(years), Some(seed), record, None) => Mode::Run {
            years: number("--years", &years)?,
            seed: number("--seed", &seed)?,
            record: record.map(PathBuf::from),
        },
        (None, None, None, Some(log)) => Mode::Replay(log.into()),
        _ => return Err(ArgsError::WrongCombination),
    };
    Ok(Args {
        data: data.map_or_else(|| "data".into(), PathBuf::from),
        player: player.map(|key| key.to_string_lossy().into_owned()),
        mode,
    })
}

pub fn number<T: std::str::FromStr>(name: &'static str, value: &OsString) -> Result<T, ArgsError> {
    let text = value.to_string_lossy();
    text.parse()
        .map_err(|_| ArgsError::BadNumber(name, text.into_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_line(line: &str) -> Result<Args, ArgsError> {
        parse(line.split_whitespace().map(OsString::from))
    }

    #[test]
    fn runs_and_replays_are_told_apart() {
        assert_eq!(
            parse_line("--seed 42 --years 10"),
            Ok(Args {
                data: "data".into(),
                player: None,
                mode: Mode::Run {
                    years: 10,
                    seed: 42,
                    record: None
                },
            })
        );
        assert_eq!(
            parse_line("--data test --play france --replay run.log"),
            Ok(Args {
                data: "test".into(),
                player: Some("france".into()),
                mode: Mode::Replay("run.log".into()),
            })
        );
    }

    #[test]
    fn arguments_that_cannot_be_followed_exactly_are_refused() {
        let cases = [
            ("", ArgsError::WrongCombination),
            ("--years 10", ArgsError::WrongCombination),
            (
                "--replay run.log --years 1 --seed 1",
                ArgsError::WrongCombination,
            ),
            (
                "--replay run.log --record copy.log",
                ArgsError::WrongCombination,
            ),
            (
                "--years 10 --seeds 42",
                ArgsError::Unknown("--seeds".into()),
            ),
            ("--years 10 --seed", ArgsError::MissingValue("--seed")),
            (
                "--years 1 --years 2 --seed 1",
                ArgsError::Repeated("--years"),
            ),
            (
                "--years -1 --seed 42",
                ArgsError::BadNumber("--years", "-1".into()),
            ),
        ];
        for (line, error) in cases {
            assert_eq!(parse_line(line), Err(error), "{line}");
        }
    }
}
