//! 78-year tech era progression, anti-deflation, and component formula checks across 20 seeds (#18).

use std::path::Path;
use std::sync::{Arc, LazyLock};

use defs::{ComponentId, Date, Defs, DesignStat, Part, Parts, TechBranch};
use sim::{explain_design, World};

/// 12-node North Atlantic map paired with the shipped 43-tech 4-era `techs.ron`, `governance.ron`,
/// and 10-good Era 2–4 buildings/methods/components for 78-year × 20-seed verification while
/// keeping `data/north_atlantic/` untouched per ADR-066.
static FULL_ERAS_SLICE: LazyLock<Arc<Defs>> = LazyLock::new(|| {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/era_slice");
    Arc::new(defs::load_defs(&dir).expect("era_slice fixture is valid"))
});

fn component_id(defs: &Defs, key: &str) -> ComponentId {
    defs.components
        .ids()
        .find(|id| defs.components[*id].key == key)
        .unwrap_or_else(|| panic!("missing component `{key}`"))
}

fn verify_component_formulas(label: &str, defs: &Defs) {
    // Ship classes spanning Era 1 Wooden Frigate -> Era 4 Super-Dreadnought.
    let classes: [(&str, &[(&str, u16)], f64, f64); 6] = [
        (
            "wooden_frigate",
            &[
                ("wooden_frigate_hull", 1),
                ("full_sail_rig", 1),
                ("oak_bulwarks", 1),
                ("long_32_pounder", 12),
            ],
            5.0,
            12.0,
        ),
        (
            "ironclad",
            &[
                ("iron_hull", 1),
                ("screw_steam_engine", 1),
                ("deep_coal_bunker", 1),
                ("iron_belt", 1),
                ("shell_gun_68", 12),
            ],
            8.0,
            15.0,
        ),
        (
            "steel_cruiser",
            &[
                ("steel_cruiser_hull", 1),
                ("triple_expansion_engine", 1),
                ("deep_coal_bunker", 1),
                ("compound_armor", 1),
                ("rifled_naval_gun", 12),
            ],
            10.0,
            18.0,
        ),
        (
            "pre_dreadnought",
            &[
                ("pre_dreadnought_hull", 1),
                ("triple_expansion_engine", 1),
                ("double_bottom_bunker", 1),
                ("harvey_armor", 1),
                ("breech_12in_gun", 8),
            ],
            9.0,
            17.0,
        ),
        (
            "dreadnought",
            &[
                ("dreadnought_hull", 1),
                ("steam_turbine", 1),
                ("double_bottom_bunker", 1),
                ("krupp_armor", 1),
                ("dreadnought_12in_turret", 10),
            ],
            14.0,
            24.0,
        ),
        (
            "super_dreadnought",
            &[
                ("super_dreadnought_hull", 1),
                ("oil_fired_turbine", 1),
                ("armored_fuel_bunker", 1),
                ("krupp_armor", 1),
                ("super_15in_turret", 10),
            ],
            18.0,
            28.0,
        ),
    ];

    let (mut prev_disp, mut prev_armor, mut prev_fp) = (0.0, 0.0, 0.0);
    for (name, spec, min_kn, max_kn) in classes {
        let list: Vec<Part> = spec
            .iter()
            .map(|(k, c)| Part {
                component: component_id(defs, k),
                count: *c,
            })
            .collect();
        let parts = Parts::new(&list).unwrap_or_else(|| panic!("{label}/{name}: invalid Parts"));
        let disp = explain_design(defs, &parts, DesignStat::Displacement, None);
        let speed = explain_design(defs, &parts, DesignStat::Speed, None);
        let range = explain_design(defs, &parts, DesignStat::Range, None);
        let armor = explain_design(defs, &parts, DesignStat::Armor, None);
        let fp = explain_design(defs, &parts, DesignStat::Firepower, None);
        assert!(
            disp > prev_disp && disp.is_finite(),
            "{label}/{name}: disp={disp}"
        );
        assert!(
            (min_kn..=max_kn).contains(&speed),
            "{label}/{name}: speed={speed:.2} kn not in [{min_kn}, {max_kn}]"
        );
        assert!(
            range >= 2_000.0 && range.is_finite(),
            "{label}/{name}: range={range}"
        );
        assert!(
            armor >= prev_armor && armor.is_finite(),
            "{label}/{name}: armor={armor}"
        );
        assert!(fp > prev_fp && fp.is_finite(), "{label}/{name}: fp={fp}");
        prev_disp = disp;
        prev_armor = armor;
        prev_fp = fp;
    }

    // Army patterns spanning Era 1 Smoothbore -> Era 4 1914 Field-Grey + Heavy Siege.
    let armies = [
        ("line_infantry", "field_battery"),
        ("rifled_infantry", "breech_battery"),
        ("breech_infantry", "steel_field_battery"),
        ("magazine_infantry", "quick_firing_battery"),
        ("machine_gun_infantry", "quick_firing_battery"),
        ("modern_assault_infantry", "heavy_siege_battery"),
    ];
    let mut prev_army_fp = 0.0;
    for (inf, art) in armies {
        let parts = Parts::new(&[
            Part {
                component: component_id(defs, inf),
                count: 4,
            },
            Part {
                component: component_id(defs, art),
                count: 2,
            },
        ])
        .expect("valid army parts");
        let soldiers = explain_design(defs, &parts, DesignStat::Soldiers, None);
        let fp = explain_design(defs, &parts, DesignStat::Firepower, None);
        assert!(
            soldiers > 0.0 && fp > prev_army_fp,
            "{label}/{inf}+{art}: fp={fp}"
        );
        prev_army_fp = fp;
    }
}

#[test]
fn all_era_ship_and_army_component_formulas_scale_cleanly() {
    let earth_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let earth = defs::load_defs(&earth_dir).expect("data/ is valid");
    verify_component_formulas("data/", &earth);
    verify_component_formulas("full_eras_slice", &FULL_ERAS_SLICE);
}

/// 78 years (1836–1914) on one seed: active powers reach Era 4 across all 3 branches without
/// deflation spirals.
pub fn check_seed(seed: u64) {
    let defs = Arc::clone(&FULL_ERAS_SLICE);
    let mut world = World::new(Arc::clone(&defs), seed);
    let last_decade = Date::new(1906, 1, 1).expect("valid date");
    let end = Date::new(1914, 1, 1).expect("valid date");

    let mut price_ratio_sum = 0.0;
    let mut price_samples = 0_u64;

    while world.state().date < end {
        world.tick_day();
        let state = world.state();
        if state.days_elapsed.is_multiple_of(7) && state.date >= last_decade {
            for market in state.nodes.market.iter() {
                for good in defs.goods.ids() {
                    let ratio = market.price[good] / defs.goods[good].base_price;
                    assert!(
                        ratio.is_finite() && ratio > 0.0,
                        "seed {seed}, {}: non-positive price for {}",
                        state.date,
                        defs.goods[good].key
                    );
                    price_ratio_sum += ratio;
                    price_samples += 1;
                }
            }
        }
    }

    let avg_price_ratio = price_ratio_sum / price_samples as f64;
    // Deflation spiral guard: prices in 1906-1914 must not collapse below 45% of base.
    assert!(
        (0.45..=2.50).contains(&avg_price_ratio),
        "seed {seed}: 1906-1914 avg price ratio {avg_price_ratio:.3} outside [0.45, 2.50]"
    );

    // Active AI powers (France and Prussia) must reach Era 4 in every branch by 1914.
    let state = world.state();
    for key in ["france", "prussia"] {
        let country = defs
            .scenario
            .countries
            .ids()
            .find(|c| defs.scenario.countries[*c].key == key)
            .expect("country exists");
        let known = &state.countries.techs[country];
        for branch in TechBranch::ALL {
            let max_era = known
                .iter()
                .filter(|t| defs.techs[**t].branch == branch)
                .map(|t| defs.techs[*t].era)
                .max()
                .unwrap_or(0);
            assert_eq!(
                max_era,
                4,
                "seed {seed}: {key} reached only era {max_era} in {branch:?} by 1914 (known: {})",
                known.len()
            );
        }
    }
}
