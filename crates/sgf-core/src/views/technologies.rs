//! What an empire has researched and is researching, as its technology window shows it.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ops::{CurrentResearch, ResearchArea, TechnologyLevel};

/// The `tech_status` of an empire. Every technology is the save's own key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EmpireTechnologies {
    /// In the order it got them.
    pub technologies: Vec<TechnologyLevel>,
    /// Physics, society and engineering.
    pub areas: Vec<AreaResearch>,
    /// The technologies always among its options, until it researches them.
    pub kept_on_offer: Vec<String>,
}

/// An empire's research in one area.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AreaResearch {
    pub area: ResearchArea,
    /// `None` when it has picked none.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current: Option<CurrentResearch>,
    /// Whether a special project takes the area's points first.
    pub special_project: bool,
    /// The points saved up, which speed up what it researches next.
    pub stored: f64,
    /// The technologies it may pick from now, as the save lists them.
    pub options: Vec<String>,
}

/// What of an empire's past its technologies ask for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EmpirePast {
    pub flags: Vec<String>,
    pub traditions: Vec<String>,
    pub ascension_perks: Vec<String>,
}
