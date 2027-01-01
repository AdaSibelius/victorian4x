//! Controls for what a government sets a number for. Each gives one order once the player lets go or
//! presses Enter, so that a drag does not give dozens.

use defs::{CountryId, GoodId, Measure, Rate, WorldCommand};
use egui::DragValue;

use super::view::View;

/// How thousandths are shown and changed.
struct Scale {
    prefix: &'static str,
    suffix: &'static str,
    /// What a whole one is shown as.
    whole: f64,
    decimals: usize,
    /// Change for each point of a drag.
    speed: f64,
}

const PERCENT: Scale = Scale {
    prefix: "",
    suffix: "%",
    whole: 100.0,
    decimals: 1,
    speed: 0.1,
};
const POUNDS: Scale = Scale {
    prefix: "£",
    suffix: "",
    whole: 1.0,
    decimals: 2,
    speed: 0.01,
};
const TEACHERS: Scale = Scale {
    prefix: "",
    ..POUNDS
};

pub fn rate(ui: &mut egui::Ui, view: &mut View<'_>, country: CountryId, rate: Rate) {
    let ordered = view.facts.ordered(|command| match command {
        WorldCommand::SetRate {
            country: c,
            rate: r,
            thousandths,
        } if (*c, *r) == (country, rate) => Some(*thousandths),
        _ => None,
    });
    let scale = match rate {
        Rate::PortDues => POUNDS,
        Rate::Schools => TEACHERS,
        _ => PERCENT,
    };
    let rules = view.facts.defs.budget.rates[rate];
    let bounds = [rules.least, rules.most];
    let measure = Measure::Rate(country, rate);
    if let Some(thousandths) = field(ui, view, measure, ordered, &scale, bounds) {
        view.order(WorldCommand::SetRate {
            country,
            rate,
            thousandths,
        });
    }
}

pub fn tariff(ui: &mut egui::Ui, view: &mut View<'_>, partner: CountryId, good: GoodId) {
    let Some(country) = view.facts.player() else {
        return;
    };
    let ordered = view.facts.ordered(|command| match command {
        WorldCommand::SetTariff {
            country: c,
            partner: p,
            good: g,
            permille,
        } if (*c, *p, *g) == (country, partner, good) => i16::try_from(*permille).ok(),
        _ => None,
    });
    let measure = Measure::TariffRate {
        importer: country,
        partner,
        good,
    };
    let chosen = field(ui, view, measure, ordered, &PERCENT, [0.0, 5.0]);
    if let Some(permille) = chosen.and_then(|permille| u16::try_from(permille).ok()) {
        view.order(WorldCommand::SetTariff {
            country,
            partner,
            good,
            permille,
        });
    }
}

/// Returns the new thousandths once there are any.
fn field(
    ui: &mut egui::Ui,
    view: &View<'_>,
    measure: Measure,
    ordered: Option<i16>,
    scale: &Scale,
    [least, most]: [f64; 2],
) -> Option<i16> {
    // A treaty may change a rate after the player set it. The first term is what was set.
    let figure = view.facts.figure(measure)?;
    let now = figure.terms.first().map_or(0.0, |term| term.amount) * 1000.0;
    let now = ordered.unwrap_or(now.round() as i16);
    let draft_id = ui.id().with(("rate", measure));
    let draft: Option<f64> = ui.data(|data| data.get_temp(draft_id));
    let mut shown = draft.unwrap_or(f64::from(now) / 1000.0 * scale.whole);
    let field = DragValue::new(&mut shown)
        .range(least * scale.whole..=most * scale.whole)
        .speed(scale.speed)
        .fixed_decimals(scale.decimals)
        .prefix(scale.prefix)
        .suffix(scale.suffix)
        .update_while_editing(false);
    let response = ui.add(field).on_hover_text("Drag, or click to type");
    if response.dragged() {
        ui.data_mut(|data| data.insert_temp(draft_id, shown));
        return None;
    }
    ui.data_mut(|data| data.remove_temp::<f64>(draft_id));
    let thousandths = (shown / scale.whole * 1000.0).round() as i16;
    let done = response.drag_stopped() || response.changed();
    (done && thousandths != now).then_some(thousandths)
}
