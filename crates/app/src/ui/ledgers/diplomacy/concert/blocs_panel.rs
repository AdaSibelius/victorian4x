//! Who protects whom, and who shares whose tariffs.

use std::collections::BTreeMap;

use defs::{CountryId, Pact, TreatyId, TreatyPhase, TreatyTerms};

use crate::selection::Subject;
use crate::ui::view::View;

pub(super) fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    for (pact, title, none) in [
        (Pact::Protection, "Spheres", "Nobody protects anyone."),
        (
            Pact::CustomsUnion,
            "Customs unions",
            "Every country has tariffs of its own.",
        ),
    ] {
        ui.strong(title);
        let blocs = led(view, pact);
        if blocs.is_empty() {
            ui.weak(none);
        }
        for (leader, followers) in blocs {
            ui.horizontal_wrapped(|ui| {
                let name = view.facts.country(leader);
                view.name(ui, name, Subject::Country(leader));
                ui.weak("leads");
                for (treaty, follower) in followers {
                    let name = view.facts.country(follower);
                    view.name(ui, name, Subject::Treaty(treaty));
                }
            });
        }
        ui.add_space(6.0);
    }
}

fn led(view: &View<'_>, pact: Pact) -> BTreeMap<CountryId, Vec<(TreatyId, CountryId)>> {
    let treaties = &view.facts.snapshot.treaties;
    let mut blocs: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for id in treaties.ids() {
        let row = &treaties[id];
        let in_force = matches!(row.phase, TreatyPhase::InForce { .. });
        if in_force && row.terms == TreatyTerms::Pact(pact) {
            let [leader, follower] = row.countries;
            blocs.entry(leader).or_default().push((id, follower));
        }
    }
    blocs
}
