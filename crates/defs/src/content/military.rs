//! Shape of `military.ron`: who builds ships and armies, and the tunable numbers behind their
//! performance, supply, and readiness. See `schema.rs` for the type parameters.

use serde::{Deserialize, Serialize};

use super::check::{Entry, Keys};
use super::error::DefsError;
use super::schema::{Amount, BuildingDef, GoodDef};
use crate::{Arm, BuildingTypeId, GoodId, IdVec};

pub(super) const FILE: &str = "military.ron";
/// Used by every data directory without its own file.
pub(super) const STANDARD: &str = include_str!("military.ron");

pub(super) type RawMilitary = MilitaryDef<String, String>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MilitaryDef<G = GoodId, B = BuildingTypeId> {
    pub yards: Vec<Yard<B>>,
    pub ships: ShipRules<G>,
    pub armies: ArmyRules<G>,
    pub supply: SupplyRules,
}

/// A building type that builds ships or equips armies.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Yard<B = BuildingTypeId> {
    pub building: B,
    pub builds: Arm,
    /// Tons of displacement, or soldiers, that one level finishes in a day when it lacks nothing.
    pub work_per_level: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShipRules<G = GoodId> {
    /// Tons that a hull weighs for each ton of its capacity.
    pub hull_weight: f64,
    /// `horsepower = displacement^(2/3) * knots^3 / admiralty_coefficient`.
    pub admiralty_coefficient: f64,
    /// Days at sea after which a ship must call at a port, whatever drives it.
    pub endurance_days: f64,
    /// What engines burn. Without it they run on nothing.
    pub fuel: Option<G>,
    /// Share of the fuel for full steam that a ship burns in port.
    pub fuel_at_anchor: f64,
    /// Used up each week by 1,000 tons of displacement.
    pub supplies: Vec<Amount<G>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArmyRules<G = GoodId> {
    /// Used up each week by 1,000 soldiers.
    pub supplies: Vec<Amount<G>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SupplyRules {
    /// Weeks of supplies that a fleet or army carries. Fuel is carried in bunkers instead.
    pub stores_weeks: f64,
    /// From 0 to 1.
    pub starting_readiness: f64,
    /// Share of the way from its readiness to its supply that a fleet or army covers each day.
    pub readiness_speed: f64,
}

impl MilitaryDef {
    /// The built-in numbers, for definitions that came without any. References to goods and
    /// buildings that do not exist there are left out.
    pub fn standard(
        goods: &IdVec<GoodId, GoodDef>,
        buildings: &IdVec<BuildingTypeId, BuildingDef>,
    ) -> Self {
        let valid = "definitions and the built-in military rules are valid";
        let goods = Keys::collect("goods.ron", goods).expect(valid);
        let buildings = Keys::collect("buildings.ron", buildings).expect(valid);
        let mut raw: RawMilitary = ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
            .from_str(STANDARD)
            .expect(valid);
        raw.yards.retain(|yard| buildings.has(&yard.building));
        raw.ships.fuel = raw.ships.fuel.filter(|fuel| goods.has(fuel));
        for supplies in [&mut raw.ships.supplies, &mut raw.armies.supplies] {
            supplies.retain(|item| goods.has(&item.good));
        }
        link(raw, &goods, &buildings).expect(valid)
    }
}

pub(super) fn link(
    raw: RawMilitary,
    goods: &Keys<GoodId>,
    buildings: &Keys<BuildingTypeId>,
) -> Result<MilitaryDef, DefsError> {
    let at = |entry| Entry { file: FILE, entry };

    let at_yards = at("yards");
    let yards = raw.yards.iter().map(|yard| {
        at_yards.positive("work_per_level", yard.work_per_level)?;
        Ok(Yard {
            building: at_yards.id("building", buildings, &yard.building)?,
            builds: yard.builds,
            work_per_level: yard.work_per_level,
        })
    });
    let yards = yards.collect::<Result<Vec<_>, DefsError>>()?;
    at_yards.distinct("building", yards.iter().map(|yard| yard.building))?;

    let (at_ships, ships) = (at("ships"), raw.ships);
    at_ships.positive("hull_weight", ships.hull_weight)?;
    at_ships.positive("admiralty_coefficient", ships.admiralty_coefficient)?;
    at_ships.positive("endurance_days", ships.endurance_days)?;
    at_ships.share("fuel_at_anchor", ships.fuel_at_anchor)?;

    let supply = at("supply");
    supply.positive("stores_weeks", raw.supply.stores_weeks)?;
    supply.share("starting_readiness", raw.supply.starting_readiness)?;
    supply.share("readiness_speed", raw.supply.readiness_speed)?;

    Ok(MilitaryDef {
        yards,
        ships: ShipRules {
            fuel: at_ships.optional_id("fuel", goods, ships.fuel.as_ref())?,
            supplies: at_ships.amounts("supplies", goods, &ships.supplies)?,
            hull_weight: ships.hull_weight,
            admiralty_coefficient: ships.admiralty_coefficient,
            endurance_days: ships.endurance_days,
            fuel_at_anchor: ships.fuel_at_anchor,
        },
        armies: ArmyRules {
            supplies: at("armies").amounts("supplies", goods, &raw.armies.supplies)?,
        },
        supply: raw.supply,
    })
}
