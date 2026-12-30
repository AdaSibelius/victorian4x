//! Everything that can be wrong with a definition directory.

use std::io;
use std::path::PathBuf;

use crate::DesignFlaw;

/// Where a problem is: the file, and the key or position of the entry in it.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{file}, `{entry}`")]
pub struct Site {
    pub file: &'static str,
    pub entry: String,
}

#[derive(Debug, thiserror::Error)]
pub enum DefsError {
    #[error("cannot read {}", path.display())]
    Read { path: PathBuf, source: io::Error },
    #[error("cannot parse {}", path.display())]
    Parse {
        path: PathBuf,
        source: Box<ron::error::SpannedError>,
    },
    #[error("{file}: `{key}` is not a valid key; use lowercase letters, digits, and `_`, starting with a letter")]
    MalformedKey { file: &'static str, key: String },
    #[error("{site}: this entry is defined twice")]
    Duplicate { site: Site },
    #[error("{file}: more entries than its ID type can number")]
    TooMany { file: &'static str },
    #[error("{site}: `{key}` in `{field}` is not defined in {target}")]
    UnknownReference {
        site: Site,
        field: &'static str,
        key: String,
        target: &'static str,
    },
    #[error("{site}: `{field}` names the same thing twice")]
    RepeatedReference { site: Site, field: &'static str },
    #[error("{site}: `{field}` must not be empty")]
    Empty { site: Site, field: &'static str },
    #[error("{site}: `{field}` is {value}, but must be {expected}")]
    BadNumber {
        site: Site,
        field: &'static str,
        value: f64,
        expected: &'static str,
    },
    #[error("{site}: the tech requires itself, directly or through other techs")]
    TechCycle { site: Site },
    #[error("{site}: era {era} tech cannot require later-era tech `{requires}` (era {req_era})")]
    TechEraOrder {
        site: Site,
        era: u8,
        requires: String,
        req_era: u8,
    },
    #[error("{site}: knows `{tech}` but not `{missing}`, which it requires")]
    MissingPrerequisite {
        site: Site,
        tech: String,
        missing: String,
    },
    #[error("{site}: the capital `{node}` is not controlled by this country")]
    CapitalNotControlled { site: Site, node: String },
    #[error("{site}: the building cannot use method `{method}`")]
    MethodNotOffered { site: Site, method: String },
    #[error("{site}: `{law}` is not a law of the kind `{field}` that needs no tech")]
    NotAStartingLaw {
        site: Site,
        field: &'static str,
        law: String,
    },
    #[error("{site}: the link starts and ends at the same node")]
    LinkToSelf { site: Site },
    #[error("{site}: {flaw}")]
    UnsoundDesign { site: Site, flaw: DesignFlaw },
    #[error("{site}: the country there does not know `{tech}`, which `{component}` requires")]
    UnknownTech {
        site: Site,
        component: String,
        tech: String,
    },
    #[error("{site}: no country controls the node")]
    NobodyThere { site: Site },
    #[error("{site}: no sea lane reaches the node")]
    NoSeaLane { site: Site },
    #[error("{site}: people are enslaved in a country whose laws forbid it")]
    EnslavedAgainstTheLaw { site: Site },
}
