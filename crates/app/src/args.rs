//! Command-line arguments. Each of them starts a campaign at once, without the start screen.

pub const USAGE: &str = "\
usage: app [--play <country>] [--seed <S>]
       app --stress [--seed <S>]

  without arguments  the start screen: a new campaign, or a saved one
  --play <country>   start on Earth as a country of data/scenario.ron, such as france, or nobody
  --seed <S>         seed of every random event, a whole number (default: 42)
  --stress           ledgers of 500 rows and more, with frame times";

const USUAL_SEED: u64 = 42;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    StartScreen,
    /// With this country for the player, or the one that the scenario suggests.
    Campaign {
        country: Option<String>,
        seed: u64,
    },
    /// See [`crate::stress`].
    Stress {
        seed: u64,
    },
}

/// `None` for arguments that the app does not have.
pub fn parse(args: &[&str]) -> Option<Mode> {
    let (mut country, mut seed, mut stress) = (None, None, false);
    let mut rest = args;
    while let [name, after @ ..] = rest {
        rest = match (*name, after) {
            ("--stress", _) if !stress => {
                stress = true;
                after
            }
            ("--play", [value, after @ ..]) if country.is_none() => {
                country = Some((*value).to_owned());
                after
            }
            ("--seed", [value, after @ ..]) if seed.is_none() => {
                seed = Some(value.parse().ok()?);
                after
            }
            _ => return None,
        };
    }
    let started = seed.is_some() || country.is_some();
    let seed = seed.unwrap_or(USUAL_SEED);
    match (stress, country) {
        (true, None) => Some(Mode::Stress { seed }),
        (true, Some(_)) => None,
        (false, country) if started => Some(Mode::Campaign { country, seed }),
        (false, _) => Some(Mode::StartScreen),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_line(line: &str) -> Option<Mode> {
        let args: Vec<&str> = line.split_whitespace().collect();
        parse(&args)
    }

    #[test]
    fn every_argument_skips_the_start_screen() {
        let campaign = |country: Option<&str>, seed| {
            let country = country.map(str::to_owned);
            Some(Mode::Campaign { country, seed })
        };
        assert_eq!(parse_line(""), Some(Mode::StartScreen));
        assert_eq!(parse_line("--play france"), campaign(Some("france"), 42));
        assert_eq!(parse_line("--seed 7"), campaign(None, 7));
        let both = campaign(Some("france"), 7);
        assert_eq!(parse_line("--play france --seed 7"), both);
        assert_eq!(parse_line("--seed 7 --play france"), both);
        assert_eq!(parse_line("--stress"), Some(Mode::Stress { seed: 42 }));
        let stress = Some(Mode::Stress { seed: 7 });
        assert_eq!(parse_line("--stress --seed 7"), stress);
    }

    #[test]
    fn wrong_arguments_are_refused_instead_of_ignored() {
        for line in [
            "--play",
            "--seed",
            "--seed x",
            "--seed -1",
            "--seed 1 --seed 2",
            "--stress --play france",
            "--stress --stress",
            "france",
        ] {
            assert_eq!(parse_line(line), None, "{line}");
        }
    }
}
