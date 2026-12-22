//! What an empire believes and how it is governed, as its page shows it.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// An empire's government and ethos, with what else a civic's requirements ask of the empire.
/// Everything is the save's own key.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EmpireGovernment {
    pub authority: Option<String>,
    /// In file order.
    pub ethics: Vec<String>,
    /// Whether the empire is a hive mind or a machine intelligence.
    pub gestalt: bool,
    /// In file order.
    pub civics: Vec<String>,
    pub origin: Option<String>,
    /// The council seats it has picked, by type; none in a 3.4 save, which has no council.
    pub seats: Vec<String>,
    /// The `type` of the country, such as `default` or `fallen_empire`.
    pub country_type: String,
    /// Whether it lives aboard arkships rather than on planets.
    pub nomadic: bool,
    pub graphical_culture: Option<String>,
    /// `None` when the save does not hold the species.
    pub founder: Option<FounderSpecies>,
}

/// The species an empire was founded by.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FounderSpecies {
    pub class: String,
    pub traits: Vec<String>,
}
