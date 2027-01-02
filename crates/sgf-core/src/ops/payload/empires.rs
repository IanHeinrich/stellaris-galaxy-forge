//! What the ops on empires take: their flags and colours, pre-FTL ages and precursors.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[cfg(doc)]
use crate::ops::Op;
use crate::ops::PlanetClassRule;

/// The map border and fill in [`Op::SetEmpireMapColors`], each a colour name from
/// `flags/colors.txt`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MapColorPair {
    pub border: String,
    pub fill: String,
}

/// An empire's flag in [`Op::SetEmpireFlag`]: the emblem's category and file under the
/// install's `flags/`, the background file under `flags/backgrounds`, and the primary and
/// secondary colours, each a colour name from `flags/colors.txt`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EmpireFlag {
    pub icon_category: String,
    pub icon_file: String,
    pub background: String,
    pub primary: String,
    pub secondary: String,
}

/// The situation whose progress takes a pre-FTL country to its next age.
pub const TECH_PROGRESS_SITUATION: &str = "pre_ftl_tech_progress_situation";

/// What the playset's scripts bring with a pre-FTL age besides the age itself, in
/// [`Op::SetPreFtlAge`], as sgf-gamedata reads it from the install.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PreFtlAgeStart {
    /// The country flags that go: those of the other ages.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub cleared_flags: Vec<String>,
    /// The country flags set beside the age's own, `recently_advanced`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub flags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub government: Option<PreFtlGovernment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub flag: Option<EmpireFlag>,
    /// The deposits it adds to the homeworld, in order, by type.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub deposits: Vec<String>,
}

impl PreFtlAgeStart {
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }
}

/// How a pre-FTL country is governed in an age.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PreFtlGovernment {
    /// The government's `type`, `gov_tribal_society`; `None` to keep the one it has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub kind: Option<String>,
    /// `None` to keep the one it has, where the script draws one at random.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub authority: Option<String>,
    pub civics: Vec<String>,
}

/// What [`Op::DeletePreFtl`] leaves of the homeworld.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PreFtlRemains {
    /// The planet as it was, with no colony.
    Planet,
    /// What the game leaves of a civilisation that destroys itself.
    TombWorld(TombWorld),
}

/// What the game's `nuke_pre_ftls_effect` does to a planet besides destroying its colony, as
/// sgf-gamedata reads it from the install.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TombWorld {
    /// The class the planet takes; `None` to keep its own, as an artificial planet does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub class: Option<PlanetClassRule>,
    /// The deposits it gains, in order, by type.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub deposits: Vec<String>,
    /// The planet flags it gains.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub flags: Vec<String>,
}

/// What a precursor's intro event leaves on an empire and the galaxy when a survey fires it,
/// as sgf-gamedata reads it from the install: what [`Op::AddPrecursor`] writes and
/// [`Op::RemovePrecursor`] takes out.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PrecursorStart {
    /// The country flags the intro sets on the empire, `vultaum_intro`.
    pub country_flags: Vec<String>,
    /// The global flags it sets.
    #[serde(default)]
    pub global_flags: Vec<String>,
    /// The event chains it begins for the empire, `vultaum_chain`.
    pub event_chains: Vec<String>,
    /// The country flags the chain's later events set as it goes on, `vultaum_1`.
    #[serde(default)]
    pub progress_flags: Vec<String>,
    /// The country flags an origin that picks the precursor before the survey sets,
    /// `lost_makers_precursor_zroni_1_selected`, which name the empire holding a precursor
    /// one of its global flags keeps to one empire of the galaxy.
    #[serde(default)]
    pub chosen_flags: Vec<String>,
    /// The event chains the planet's first site or anomaly begins once it is completed.
    #[serde(default)]
    pub progress_chains: Vec<String>,
    /// What the intro places on the planet surveyed, which the op's `body` names.
    #[serde(default)]
    pub planet: PrecursorPlanet,
}

/// What a precursor's intro places on the planet surveyed: a dig site, a deposit, an anomaly
/// the empire has found, the planet's `prevent_anomaly`, and flags on the planet, its system
/// and the empire, some named by one of them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PrecursorPlanet {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub dig_site: Option<PrecursorSite>,
    /// A deposit type, `d_zro_deposit_2`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub deposit: Option<String>,
    /// An anomaly category, `STORMS_PREC_ONE`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub anomaly: Option<String>,
    #[serde(default)]
    pub prevent_anomaly: bool,
    #[serde(default)]
    pub flags: Vec<PrecursorFlag>,
}

impl PrecursorPlanet {
    /// Whether the intro places nothing on a planet.
    pub fn is_empty(&self) -> bool {
        self.dig_site.is_none()
            && self.deposit.is_none()
            && self.anomaly.is_none()
            && !self.prevent_anomaly
            && self.flags.is_empty()
    }
}

/// A dig site an intro creates: its type and its first stage's difficulty.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PrecursorSite {
    pub site_type: String,
    pub difficulty: i32,
    /// As [`Op::AddDigSite`]'s `days`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub days: Option<u32>,
}

/// A flag an intro sets on the planet surveyed, its system or the empire, its name ending in
/// the id of `suffix` when the script names it by a scope, `first_zroni_site@root.owner`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PrecursorFlag {
    pub holder: PrecursorScope,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub suffix: Option<PrecursorScope>,
}

/// What a precursor's intro names: the empire, the planet surveyed or that planet's system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum PrecursorScope {
    Country,
    Planet,
    System,
}

/// A technology and how many times it is researched, in [`Op::SetTechnologies`]: 1 for most, more
/// for a repeatable one, and 0 for one the empire does not have.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TechnologyLevel {
    pub technology: String,
    pub level: u32,
}

/// One of the three fields of research, each with its own slot and its own stored points.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ResearchArea {
    Physics,
    Society,
    Engineering,
}

impl ResearchArea {
    /// In the order a save lists them.
    pub const ALL: [Self; 3] = [Self::Physics, Self::Society, Self::Engineering];

    /// The key a save and the install name it by.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Physics => "physics",
            Self::Society => "society",
            Self::Engineering => "engineering",
        }
    }
}

/// What an empire is researching in one area, and the points it has put into it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CurrentResearch {
    pub technology: String,
    pub progress: f64,
}

/// The flags of the galaxy that change as the war in [`Op::DeleteWar`] ends.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WarFlags {
    /// Those that say the war is on.
    pub cleared: Vec<String>,
    /// Those that say it was.
    pub set: Vec<String>,
}

impl WarFlags {
    pub fn is_empty(&self) -> bool {
        self.cleared.is_empty() && self.set.is_empty()
    }
}
