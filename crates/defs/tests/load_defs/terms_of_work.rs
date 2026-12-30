//! The land and labor laws of a country, and people held in slavery under them.

use std::fs;

use defs::{load_defs, DefsError, LawId};

use crate::fixture::{copy_of_valid, load_with};

const SCENARIO: &str = "scenario.ron";
/// The start of the entry of France, which has no laws of its own in the fixture.
const FRANCE: &str = "treasury: 50000.0,";
const PARIS: &str = "(node: \"paris\", profession: \"laborers\", size: 90000)";

fn with_laws(name: &str, laws: &str) -> Result<defs::Defs, DefsError> {
    let to = format!("{FRANCE} laws: [{laws}],");
    load_with(name, SCENARIO, FRANCE, &to)
}

#[test]
fn a_country_starts_with_its_own_laws_and_otherwise_with_the_usual_ones() {
    let defs = with_laws("own_laws", "\"serfdom\", \"slavery\"").expect("it is valid");
    let mut countries = defs.scenario.countries.iter();
    let laws = countries.by_ref().map(|def| defs.governance.laws_of(def));
    let laws: Vec<_> = laws.map(|laws| laws.each()).collect();
    assert_eq!(laws[0], [0, 2, 4, 6, 9, 11].map(LawId));
    assert_eq!(laws[1], [0, 2, 4, 8, 10, 11].map(LawId));
    let bondage = |law: u8| defs.governance.laws[LawId(law)].effect.is_bondage();
    assert!(bondage(8) && bondage(10));
    assert!(!bondage(6) && !bondage(7) && !bondage(9));
}

#[test]
fn a_country_has_one_law_of_each_kind_and_none_that_needs_a_tech() {
    let two = with_laws("two_laws", "\"serfdom\", \"tenancy\"");
    assert!(
        matches!(&two, Err(DefsError::RepeatedReference { field, .. }) if *field == "laws"),
        "{two:?}"
    );
    let later = with_laws("later_law", "\"low_tax\"");
    assert!(
        matches!(&later, Err(DefsError::NotAStartingLaw { field, .. }) if *field == "laws"),
        "{later:?}"
    );
    let unknown = with_laws("unknown_law", "\"feudalism\"");
    assert!(
        matches!(&unknown, Err(DefsError::UnknownReference { target, .. })
            if *target == "governance.ron"),
        "{unknown:?}"
    );
}

#[test]
fn people_are_enslaved_only_where_the_law_allows_it() {
    let enslaved = PARIS.replace("90000", "10000, enslaved: true");
    let both = format!("{PARIS}, {enslaved}");
    let forbidden = load_with("enslaved_in_france", SCENARIO, PARIS, &both);
    assert!(
        matches!(&forbidden, Err(DefsError::EnslavedAgainstTheLaw { site }) if site.entry == "pop 4"),
        "{forbidden:?}"
    );
    // Next to the free people of the same trade, under a law that allows it everywhere.
    let dir = copy_of_valid("enslaved_everywhere");
    for (file, from, to) in [
        (
            "governance.ron",
            "labor: \"free_labor\"",
            "labor: \"slavery\"",
        ),
        (SCENARIO, PARIS, both.as_str()),
    ] {
        let path = dir.join(file);
        let text = fs::read_to_string(&path).expect("the copy is readable");
        assert!(text.contains(from), "{from}");
        fs::write(&path, text.replacen(from, to, 1)).expect("the copy is writable");
    }
    let defs = load_defs(&dir).expect("slavery is legal");
    let pops = defs.scenario.pops.iter();
    let people: Vec<_> = pops
        .filter(|pop| pop.node.0 == 2)
        .map(|pop| (pop.size, pop.enslaved))
        .collect();
    assert_eq!(people, [(90_000, false), (10_000, true)]);
}
