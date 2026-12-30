//! What makes countries give in without a war, and tired of one.

use serde::{Deserialize, Serialize};

use super::check::Entry;
use super::diplomacy::PactTerms;
use super::error::DefsError;

/// What weighs on countries short of war, and what war does to them at home.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PressureRules {
    pub partition: PactTerms,
    /// Points for a partition that leaves a country all free frontiers.
    pub frontiers_weight: f64,
    /// Points that granting the service of a debt costs.
    pub debt_service: f64,
    /// Share of the tariffs that goes to foreign lenders then.
    pub debt_service_share: f64,
    /// Points of submission if fleets could close the whole way to a port.
    pub gunboats: f64,
    /// Points of exhaustion for losing as much as all forces of a side together.
    pub own_losses: f64,
    /// The same for each day on which the enemy closed all its sea lanes.
    pub own_trade_stopped: f64,
    /// Unrest for each point of exhaustion.
    pub unrest_per_point: f64,
    /// Points of relations lost while two great powers build ships against each other.
    pub naval_race: f64,
}

impl PressureRules {
    pub(super) fn check(&self, pressure: Entry<'_>) -> Result<(), DefsError> {
        pressure.not_negative("frontiers_weight", self.frontiers_weight)?;
        pressure.not_negative("debt_service", self.debt_service)?;
        pressure.share("debt_service_share", self.debt_service_share)?;
        pressure.not_negative("gunboats", self.gunboats)?;
        pressure.not_negative("own_losses", self.own_losses)?;
        pressure.not_negative("own_trade_stopped", self.own_trade_stopped)?;
        pressure.not_negative("unrest_per_point", self.unrest_per_point)?;
        pressure.not_negative("naval_race", self.naval_race)
    }
}
