//! What a scenario body's initializer leaves to chance, and what it states.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::details::{Bounds, CountRange, ListMember, RawStatement, SourceLine, VariableUse};

/// What a scenario body's initializer says of it beyond a save's fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BodySpawn {
    /// `false` when the game may not spawn the body: a copy past the low end of its block's
    /// ranged `count`, or a body around one.
    pub always: bool,
    /// Which copy of its block it is, from 1.
    pub copy: u32,
    /// How many copies its block spawns.
    pub count: CountRange,
    /// How the game decides the body's class.
    pub class: SpawnClass,
    /// The class an unconditional `change_pc` gives the body once it spawns.
    pub changed_class: Option<String>,
    /// The size an unconditional `set_planet_size` gives the body once it spawns.
    pub changed_size: Option<u32>,
    /// The deposit statements its `init_effect` runs unconditionally, in order.
    pub deposits: Vec<DepositStep>,
    /// `deposit_blockers = none`: the body rolls no blockers.
    pub no_blockers: bool,
    /// The planet features the block and its `init_effect` state.
    pub features: StatedFeatures,
    /// The anomalies the block and its `init_effect` state, and what prevents others.
    pub anomalies: StatedAnomalies,
    /// The model it is drawn as: an unconditional `set_planet_entity`'s, else `entity`.
    pub entity: Option<String>,
    /// The name an unconditional `set_name` gives it.
    pub name: Option<String>,
    /// The block's `flags`, then each `set_planet_flag` and `set_star_flag` its
    /// `init_effect` runs unconditionally.
    pub flags: Vec<String>,
    /// `starting_planet = yes`: a planet an empire can start on.
    pub starting_planet: bool,
    /// `home_planet = yes`: the home planet of whoever is placed in the system.
    pub home_planet: bool,
    /// Every statement of the block this reader does not model, as written.
    pub other_keys: Vec<RawStatement>,
    /// Each statement of its `init_effect` this reader does not model, as written.
    pub script: Vec<RawStatement>,
    /// The `inline_script` its block was read from, by its `script`.
    pub from_script: Option<String>,
    /// Each value of the block written as an `@variable`.
    pub variables: Vec<VariableUse>,
    /// Whether a class the game can draw for it fits the orbit it lands at, and so whether it
    /// spawns. `None` when neither its class nor that of a body it orbits is drawn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub orbit_fit: Option<OrbitFit>,
    /// Whether it has a ring: fixed by `has_ring`, or rolled on its class's `chance_of_ring`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ring: Option<SpawnRing>,
    /// The deposits its own roll can give it, beside those its `init_effect` states.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub rolled_deposits: Option<SpawnPool>,
    /// The planet features (`pm_*`) its own roll can give it, beside those its block states.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub rolled_features: Option<SpawnPool>,
    /// The name the game gives it. `None` for a body the game never spawns.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub naming: Option<SpawnName>,
    /// Where its `planet` or `moon` block is written: the inline script's file when it was read
    /// from one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub at: Option<SourceLine>,
}

/// Whether the game can draw a body a class at the orbits it can land at. A draw that no class
/// fits gives no body, and no body around it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum OrbitFit {
    /// A class fits at every orbit it can land at, around every star the system can draw.
    Always,
    /// At some orbits, or around some stars, no class fits: the game may not spawn it.
    Sometimes,
    /// No class fits at any orbit it can land at: the game never spawns it.
    Never,
    /// The system's star class is not one the install defines, so what fits cannot be told.
    Unknown,
}

/// A body's ring.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case", tag = "state")]
pub enum SpawnRing {
    /// `has_ring`, or a body that never has one: a star, a moon, or a class with no
    /// `chance_of_ring`.
    Fixed { ring: bool },
    /// Rolled when the body spawns. `chance`, 0 to 1, is its class's `chance_of_ring`, or for a
    /// drawn class the chance over the classes the draw gives; `None` when that varies with the
    /// orbit it lands at or the star the system draws.
    Rolled { chance: Option<f64> },
    /// Its class cannot be told before the game starts.
    Unknown,
}

/// What a body's own roll can give it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case", tag = "state")]
pub enum SpawnPool {
    /// It rolls none: its block blocks the roll, or its `init_effect` clears what it rolls.
    Fixed,
    /// Each thing the roll can draw, in the install's order.
    Rolled { entries: Vec<PoolEntry> },
    /// Its class cannot be told before the game starts, so nor can what it rolls.
    Unknown,
}

/// What a scenario body rolls once its class is `class`: its size, ring, deposits and planet
/// features, worked out as for a body whose block names that class.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ClassRolls {
    pub body: u32,
    pub class: String,
    /// The size it can be as that class; `None` when neither its block nor the class gives one.
    pub size: Option<Bounds>,
    pub ring: SpawnRing,
    pub deposits: SpawnPool,
    pub features: SpawnPool,
}

/// One thing a body's roll can draw.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PoolEntry {
    pub key: String,
    /// The chance, 0 to 1, that one draw gives it. For a deposit, among the draws that give
    /// one, whatever the galaxy's Resource Abundance; for a planet feature, the body's first
    /// draw. `None` when it varies with the class, size or surroundings the game draws.
    pub chance: Option<f64>,
}

/// The name the game gives a body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case", tag = "state")]
pub enum SpawnName {
    /// The block's `name`, or the name an unconditional `set_name` gives it, which wins.
    Fixed { name: String },
    /// Named after its system or the body it orbits, as a save writes the name: the
    /// localisation key `format` (`STAR_NAME_1_OF_2`, `PLANET_NAME_FORMAT`,
    /// `SUBPLANET_NAME_FORMAT`) with `$NAME$` or `$PARENT$` the name of `parent`, or of the
    /// system when `parent` is `None`, and `$NUMERAL$` one of `numerals`: one when it is
    /// certain, several when bodies before it may not spawn, none for a star.
    Template {
        format: String,
        parent: Option<u32>,
        numerals: Vec<String>,
    },
    /// Drawn when the game generates the galaxy: an asteroid's, from the asteroid name lists.
    Unknown,
}

/// How the game decides a body's class.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case", tag = "state")]
pub enum SpawnClass {
    /// The block names the class, or the system's fixed star class gives a star its own.
    Fixed { class: String },
    /// The game draws it when it generates the galaxy.
    Rolled { pool: ClassPool },
    /// The game decides it at the start in a way the install cannot tell; `written` is the
    /// block's `class`.
    Unknown {
        written: String,
        reason: UnknownClass,
    },
}

/// What a rolled class is drawn from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum ClassPool {
    /// `random`, `random_colonizable`, `random_non_colonizable` or `random_asteroid`: the
    /// engine's draw among the classes that fit the body's orbit.
    Random {
        draw: String,
        /// The classes the draw can give at some orbit the body can land at, around some star
        /// the system can draw; `None` when the system's star class is not one the install
        /// defines.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        at_orbit: Option<Vec<PoolClass>>,
    },
    /// A planet `rl_` list.
    PlanetList {
        list: String,
        members: Vec<ListMember>,
        /// Always `None`: whether the game holds a list's draw to the body's orbit, as it does
        /// a random draw, is unknown, so `members` lists every class the draw can give.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        at_orbit: Option<Vec<PoolClass>>,
    },
    /// A star whose system's class is drawn from the star list `list`.
    StarList { list: String },
}

/// A class a drawn body can be given.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PoolClass {
    pub class: String,
    /// Its weight in the draw: its `spawn_odds` times the star class's factor for it. `None`
    /// for a planet list's member, the list being drawn evenly (assumed), and when the factor
    /// varies with the star the system draws.
    pub weight: Option<f64>,
}

/// Why a body's class cannot be told before the game starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum UnknownClass {
    /// `ideal_planet_class`, `ideal_design_class` or `random_non_ideal`: decided by the
    /// empire at the root of the initializer tree, which a placed system has none of.
    Ideal,
    /// A `change_pc` under a condition, a loop or a random choice.
    Script,
    /// No class or list of the install has the key, or the star's system names no star
    /// class the install defines.
    Undefined,
}

/// A deposit statement of a body's `init_effect`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum DepositStep {
    Add {
        deposit: String,
    },
    /// `set_deposit`, with the deposit's own `category`.
    Set {
        deposit: String,
        category: Option<String>,
        replaces: DepositReplacement,
    },
    /// `clear_deposits`: every deposit, or those of one category.
    Clear {
        category: Option<String>,
    },
    AddBlocker {
        deposit: String,
    },
    ClearBlockers,
}

/// Which of a body's deposits a `set_deposit` replaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum DepositReplacement {
    /// Every deposit.
    All,
    /// The deposits of its own category.
    Category,
    /// The install does not say: the game's effect list says only that it "replaces
    /// resource deposit on the scoped planet".
    Unknown,
}

/// The planet features an initializer states for a body.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StatedFeatures {
    /// `modifier = pm_…`: the feature the block gives. That it is given beside the body's own
    /// roll, not in place of it, is assumed.
    pub modifier: Option<String>,
    /// `modifiers = none`: the body rolls no features.
    pub none: bool,
    /// An unconditional `clear_planet_modifiers`.
    pub cleared: bool,
    /// Each unconditional `add_modifier`, in order.
    pub added: Vec<AddedModifier>,
}

/// An `add_modifier`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AddedModifier {
    pub modifier: String,
    /// Its `days`, negative for one that never runs out; `None` when it states none.
    pub days: Option<f64>,
}

/// The anomalies an initializer states for a body.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StatedAnomalies {
    /// The block's `anomaly`, then each unconditional `add_anomaly`'s category.
    pub categories: Vec<String>,
    /// What stops generic anomalies appearing on it when it is surveyed.
    pub prevented: Option<AnomalyPrevention>,
}

/// Where a body's generic anomalies are prevented.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum AnomalyPrevention {
    /// An unconditional `prevent_anomaly` in its own `init_effect`.
    Body,
    /// The system's `prevent_anomalies`.
    System,
}
