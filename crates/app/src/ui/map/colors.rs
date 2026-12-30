//! Dark-console color palettes and clamped scales for the 6 schematic map lenses.

use defs::CountryId;
use egui::Color32;

/// Two thirds of the largest price rise a shortage can cause (ADR-006; matches `alerts.rs`).
pub const SHORTAGE_THRESHOLD: f64 = 0.5;
pub const TIGHT_THRESHOLD: f64 = 0.25;
pub const CONGESTION_THRESHOLD: f64 = 0.9;

/// Distinct muted-jewel palette for countries on the dark console canvas.
pub fn country_color(owner: Option<CountryId>) -> Color32 {
    const PALETTE: [Color32; 24] = [
        Color32::from_rgb(208, 88, 98),   // Britain: crimson rose
        Color32::from_rgb(84, 148, 224),  // France: royal sapphire
        Color32::from_rgb(206, 168, 78),  // Prussia: iron-gold ochre
        Color32::from_rgb(214, 200, 128), // Austria: Habsburg pale gold
        Color32::from_rgb(76, 164, 114),  // Russia: forest emerald
        Color32::from_rgb(120, 186, 148), // Ottoman: seafoam sage
        Color32::from_rgb(96, 134, 214),  // United States: federal indigo
        Color32::from_rgb(224, 174, 72),  // Qing China: imperial amber
        Color32::from_rgb(220, 148, 72),  // Spain: saffron ochre
        Color32::from_rgb(92, 162, 132),  // Portugal: maritime green
        Color32::from_rgb(224, 128, 68),  // Netherlands: burnt orange
        Color32::from_rgb(196, 178, 94),  // Belgium: flax gold
        Color32::from_rgb(196, 98, 108),  // Switzerland: alpine red
        Color32::from_rgb(112, 176, 204), // Piedmont: Savoy azure
        Color32::from_rgb(164, 112, 198), // Two Sicilies: royal violet
        Color32::from_rgb(210, 192, 152), // Papal States: parchment ivory
        Color32::from_rgb(154, 126, 192), // Tuscany: iris lilac
        Color32::from_rgb(104, 166, 214), // Bavaria: Bavarian blue
        Color32::from_rgb(174, 144, 96),  // Hanover: bronze tan
        Color32::from_rgb(138, 182, 112), // Saxony: meadow olive
        Color32::from_rgb(192, 104, 118), // Denmark: Nordic rose
        Color32::from_rgb(86, 142, 196),  // Sweden-Norway: fjord blue
        Color32::from_rgb(102, 176, 212), // Greece: Aegean cyan
        Color32::from_rgb(186, 118, 148), // Secondary plum
    ];
    match owner {
        Some(id) => PALETTE[id.0 as usize % PALETTE.len()],
        None => Color32::from_rgb(128, 140, 156),
    }
}

pub fn price_color(over_base: f64) -> Color32 {
    if !over_base.is_finite() {
        return Color32::from_rgb(130, 138, 150);
    }
    let t = over_base.clamp(-0.75, 0.75);
    if t >= SHORTAGE_THRESHOLD {
        Color32::from_rgb(224, 84, 84)
    } else if t >= TIGHT_THRESHOLD {
        lerp_color(
            Color32::from_rgb(226, 170, 74),
            Color32::from_rgb(224, 84, 84),
            ((t - TIGHT_THRESHOLD) / (SHORTAGE_THRESHOLD - TIGHT_THRESHOLD)) as f32,
        )
    } else if t >= 0.0 {
        lerp_color(
            Color32::from_rgb(122, 136, 154),
            Color32::from_rgb(226, 170, 74),
            (t / TIGHT_THRESHOLD) as f32,
        )
    } else {
        lerp_color(
            Color32::from_rgb(122, 136, 154),
            Color32::from_rgb(76, 154, 234),
            ((-t) / 0.5).min(1.0) as f32,
        )
    }
}

pub fn shortage_color(over_base: f64) -> Color32 {
    if !over_base.is_finite() || over_base < TIGHT_THRESHOLD {
        Color32::from_rgb(72, 86, 104)
    } else if over_base < SHORTAGE_THRESHOLD {
        Color32::from_rgb(220, 162, 72)
    } else {
        Color32::from_rgb(224, 78, 78)
    }
}

pub fn load_color(load: f64, surcharge: f64) -> Color32 {
    if !load.is_finite() || load <= 0.005 {
        Color32::from_rgb(78, 90, 106)
    } else if load >= CONGESTION_THRESHOLD || surcharge > 0.0 {
        Color32::from_rgb(235, 84, 84)
    } else if load >= 0.5 {
        Color32::from_rgb(230, 178, 76)
    } else {
        Color32::from_rgb(74, 186, 178)
    }
}

pub fn sol_color(sol: f64) -> Color32 {
    if !sol.is_finite() {
        return Color32::from_rgb(100, 110, 124);
    }
    let s = sol.clamp(0.0, 20.0);
    if s < 5.0 {
        Color32::from_rgb(224, 82, 82)
    } else if s < 10.0 {
        Color32::from_rgb(224, 158, 66)
    } else if s < 15.0 {
        Color32::from_rgb(76, 174, 160)
    } else {
        Color32::from_rgb(82, 196, 120)
    }
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgb(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()))
}
