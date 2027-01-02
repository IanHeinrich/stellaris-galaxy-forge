//! How relations are worded, and how long a truce lasts.

use super::{Defines, GAMEPLAY, number};

/// `NGameplay`: how long a truce lasts, and where the game's words for relations begin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DiplomacyDefines {
    pub truce_years: u32,
    /// Relations this high or higher.
    pub excellent: f64,
    pub good: f64,
    /// Relations this low or lower.
    pub poor: f64,
    pub terrible: f64,
}

impl DiplomacyDefines {
    pub const VANILLA: Self = Self {
        truce_years: 10,
        excellent: 750.0,
        good: 300.0,
        poor: -300.0,
        terrible: -750.0,
    };

    pub(crate) fn load(defines: &Defines<'_>) -> Self {
        let opinion = |key, vanilla| defines.or(GAMEPLAY, key, vanilla, number);
        Self {
            truce_years: defines.whole("TRUCE_YEARS", Self::VANILLA.truce_years),
            excellent: opinion("OPINION_EXCELLENT", Self::VANILLA.excellent),
            good: opinion("OPINION_GOOD", Self::VANILLA.good),
            poor: opinion("OPINION_POOR", Self::VANILLA.poor),
            terrible: opinion("OPINION_TERRIBLE", Self::VANILLA.terrible),
        }
    }
}
