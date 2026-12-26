//! What the ops on the map take: systems, lanes, wormholes, heights and the galaxy's settings, and
//! what a flag or an event target is on.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[cfg(doc)]
use crate::ops::Op;
use crate::projections::galaxy::SpawnScript;

/// One setting of a save's `galaxy` block and its new value in [`Op::SetGalaxySetting`], the
/// tag being the key the save writes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "key", content = "value", rename_all = "snake_case")]
pub enum GalaxySetting {
    Difficulty(String),
    DifficultyAdjustedAiModifiers(bool),
    /// `scaling_off` and its like, or the `no` of a 3.4 save.
    Scaling(String),
    Aggressiveness(String),
    CrisisType(String),
    /// The crisis strength multiplier.
    #[serde(rename = "crises")]
    CrisisStrength(f64),
    /// Years after 2200, as are the end-game and victory years.
    MidGameStart(u32),
    EndGameStart(u32),
    VictoryYear(u32),
    CosmicStormEarlyGameSpawnChanceScale(f64),
    CosmicStormMidGameSpawnChanceScale(f64),
    CosmicStormLateGameSpawnChanceScale(f64),
    CosmicStormEarlyGameSpawnMaxCap(u32),
    CosmicStormMidGameSpawnMaxCap(u32),
    CosmicStormLateGameSpawnMaxCap(u32),
    CosmicStormSpawnCooldownScale(f64),
    CosmicStormDevastation(f64),
    VoidwormsScaling(f64),
    CutholoidsScaling(f64),
    FallenEmpireStrengthScale(f64),
    Technology(f64),
    Traditions(f64),
    TechnologyDifficultyScale(String),
    NavalCapacityMult(f64),
    CommandLimitGalaxyMult(f64),
    /// What a 3.x save holds in place of `logistic_ceiling_v2`.
    LogisticCeiling(f64),
    LogisticCeilingV2(f64),
    GrowthScale(f64),
    LogisticsFleetUpkeepCosts(f64),
    LogisticsPlanetDeficitCosts(f64),
    IdeologyReachScaling(f64),
}

/// One system to add in [`Op::AddSystems`]: an [`Op::AddSystem`] with its id given.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct NewSystem {
    pub system: u32,
    pub x: f64,
    pub y: f64,
    pub name: Option<String>,
    pub initializer: Option<String>,
    pub spawn_weight: Option<f64>,
    #[serde(default)]
    pub spawn_script: Option<SpawnScript>,
}

/// The two ends of a pair in [`Op::AddWormholePair`], each as x/y about its star.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PairPoints {
    pub a: (f64, f64),
    pub b: (f64, f64),
}

/// One system's destination in [`Op::MoveSystems`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SystemMove {
    pub system: u32,
    pub x: f64,
    pub y: f64,
}

/// One system's height in [`Op::SetSystemHeights`]: its `coordinate.visual_height`, or
/// `None` for none.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SystemHeight {
    pub system: u32,
    pub height: Option<f64>,
}

/// One lane to add in [`Op::AddLanePairs`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LanePair {
    pub a: u32,
    pub b: u32,
    pub bridge: bool,
}

/// One end of a lane a bulk add lays: the `index`th new system, or a system the document
/// holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LaneEnd {
    New { index: u32 },
    Held { system: u32 },
}

/// What a global event target of [`Op::AddEventTarget`] names: a body, a system or a country.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EventTargetOf {
    Body { body: u32 },
    System { system: u32 },
    Country { country: u32 },
}

/// Whose `flags` block an [`Op::AddFlag`] or [`Op::RemoveFlag`] writes: the save's global
/// flags, or a system's, a body's or a country's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FlagHolder {
    Galaxy,
    System { system: u32 },
    Body { body: u32 },
    Country { country: u32 },
}

impl FlagHolder {
    /// The event target that names the same entity; `None` for the galaxy.
    pub fn target(self) -> Option<EventTargetOf> {
        match self {
            Self::Galaxy => None,
            Self::System { system } => Some(EventTargetOf::System { system }),
            Self::Body { body } => Some(EventTargetOf::Body { body }),
            Self::Country { country } => Some(EventTargetOf::Country { country }),
        }
    }
}
