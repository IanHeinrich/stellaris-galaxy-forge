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

/// The seats every council has: an empire's, a nomadic one's, and a gestalt one's in 4.x and in
/// 3.9.
pub const STANDARD_SEATS: [&str; 14] = [
    "councilor_defense",
    "councilor_defense_nomadic",
    "councilor_research",
    "councilor_research_nomadic",
    "councilor_state",
    "councilor_state_nomadic",
    "councilor_gestalt_cognitive",
    "councilor_gestalt_growth",
    "councilor_gestalt_legion",
    "councilor_gestalt_regulatory",
    "councilor_gestalt_admiral",
    "councilor_gestalt_general",
    "councilor_gestalt_governor",
    "councilor_gestalt_scientist",
];
/// The start of the types of a ruler's own seat, one for each authority.
pub const RULER_SEAT: &str = "councilor_ruler_";

/// Whether the council seat type `seat` is one every council has, which no civic brings.
pub fn standard_seat(seat: &str) -> bool {
    STANDARD_SEATS.contains(&seat) || seat.starts_with(RULER_SEAT)
}
