//! What a scenario system's initializer says of the system, its structures and its effects.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::details::Bounds;

/// What a scenario system's initializer says of the system beyond a save's fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SystemSpawn {
    /// How the game decides the system's star class.
    pub star: SpawnStar,
    /// The fewest and the most planets the initializer can spawn, its stars, moons and
    /// asteroids aside. `None` when an `inline_script` the install has no text for places
    /// bodies, so the game's count cannot be told.
    pub planets: Option<CountRange>,
    /// The fewest and the most moons, asteroids aside; `None` as for `planets`.
    pub moons: Option<CountRange>,
    /// The fewest and the most bodies of an asteroid class, or drawn as one; `None` as for
    /// `planets`.
    pub asteroids: Option<CountRange>,
    /// The `inline_script` that gives the system its star class and every body, by its
    /// `script`.
    pub from_script: Option<String>,
    /// The system's `flags`, then each `set_star_flag` its `init_effect` runs unconditionally.
    pub flags: Vec<String>,
    /// `namelist`: the star name list the system's name is drawn from.
    pub namelist: Option<String>,
    /// `prevent_anomalies = yes`: no generic anomaly appears on its bodies when surveyed.
    pub prevent_anomalies: bool,
    /// `primitive_system = yes`.
    pub primitive_system: bool,
    /// `inner_radius_offset`, as written. No game file says how the game applies it.
    pub inner_radius_offset: Option<f64>,
    /// `outer_radius_offset`, as written. No game file says how the game applies it.
    pub outer_radius_offset: Option<f64>,
    /// Each `create_archaeological_site` written directly in the system's own `init_effect`,
    /// on no body.
    pub sites: Vec<String>,
    /// Each `create_ambient_object` the system's and its bodies' `init_effect`s run.
    pub ambient_objects: Vec<AmbientObject>,
    /// Each `add_modifier` the scenario's own `effect` block runs on the system, in file order.
    pub modifiers: Vec<EffectModifier>,
    /// How a random galaxy places the initializer: kept as written, whatever a placed
    /// system makes of them.
    pub usage: Option<String>,
    /// `usage_odds`: the weight a random galaxy draws the initializer with for its `usage`.
    pub usage_odds: Option<UsageOdds>,
    /// `spawn_chance`, `@variable`s resolved.
    pub spawn_chance: Option<f64>,
    /// `scaled_spawn_chance`, `@variable`s resolved.
    pub scaled_spawn_chance: Option<f64>,
    /// `max_instances`: the most systems a random galaxy makes from the initializer.
    pub max_instances: Option<u32>,
    /// Each `neighbor_system` block.
    pub neighbors: Vec<NeighborSystem>,
    /// Every statement of the block this reader does not model, as written.
    pub other_keys: Vec<RawStatement>,
    /// Each statement of the system's `init_effect` this reader does not model, as written.
    pub script: Vec<RawStatement>,
    /// Each `inline_script` read in place of its call.
    pub inline_scripts: Vec<InlineScriptUse>,
    /// Each value of the block written as an `@variable`.
    pub variables: Vec<VariableUse>,
    /// The `inner_radius` the game derives from the bodies it places, at fewest and most:
    /// the fewest from the bodies certain to spawn at their nearest, the most from every body
    /// that can spawn at its furthest. `min == max` when every body is fixed. The radius
    /// offsets are not applied. `None` when an `inline_script` the install has no text for
    /// places bodies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub inner_radius: Option<Bounds>,
    /// The `radius` of each of the details' `belts`, in order, as written: a range when the
    /// game draws it, which the details' belt shows at its midpoint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub belt_radii: Option<Vec<Bounds>>,
}

/// A system's star class: fixed, drawn from a star list, or not one the install defines.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case", tag = "state")]
pub enum SpawnStar {
    /// `class = sc_…`.
    Fixed { class: String },
    /// `class = rl_…`: the game draws one of `members` when it generates the galaxy.
    Rolled {
        list: String,
        members: Vec<ListMember>,
    },
    /// The initializer names no star class or list the install defines; `None` when it
    /// names none at all.
    Unknown { written: Option<String> },
}

/// The fewest and the most of something a draw can give, both included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CountRange {
    /// The fewest, included.
    pub min: u32,
    /// The most, included.
    pub max: u32,
}

/// One entry of an `rl_` list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ListMember {
    pub key: String,
    /// A star class's `spawn_odds`. `None` for a planet list, whose file gives no weights,
    /// and for a star class the install does not define.
    pub weight: Option<f64>,
}

/// A `create_ambient_object`: one an initializer creates, or one the scenario's own `effect`
/// block does.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AmbientObject {
    /// Its `type`.
    pub kind: String,
    pub place: AmbientPlace,
    pub origin: RowOrigin,
}

/// An `add_modifier` the scenario's own `effect` block runs on its system.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EffectModifier {
    /// Its `modifier`.
    pub modifier: String,
    /// Its `days` where written as a number, `-1` for good.
    pub days: Option<f64>,
    /// The editor takes it out where it stands; false for a shape it leaves as written, such
    /// as one lasting some days.
    pub editable: bool,
}

/// Where an ambient object stands.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case", tag = "place")]
pub enum AmbientPlace {
    /// At the body whose `init_effect` creates it.
    Body { body: u32 },
    /// At `x`, `y` about the system's main star in the save frame, as the editor's own
    /// `set_location` writes it.
    Point { x: f64, y: f64 },
    /// At a spot the game picks.
    Random,
}

/// Where a row of a scenario system's Megastructures or Ambient objects comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case", tag = "from")]
pub enum RowOrigin {
    /// The system's initializer places it.
    Initializer,
    /// The scenario's own `effect` block places it. `id` is what the ops address it by, a
    /// ruin's row id; `editable` says the editor edits it where it stands, and is false for a
    /// shape it leaves as written.
    Effect { id: u32, editable: bool },
}

/// An initializer's `usage_odds`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum UsageOdds {
    Number {
        value: f64,
    },
    /// A scalar that is neither a number nor an `@variable` the install defines, as written.
    Unknown {
        written: String,
    },
    /// A block of conditions, as written, with the `base` it writes.
    Script {
        text: String,
        base: Option<f64>,
    },
}

/// A `neighbor_system` block: the initializer it places and how far away.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NeighborSystem {
    pub initializer: String,
    /// `distance`.
    pub distance: Option<Bounds>,
    /// `hyperlane_jumps`.
    pub hyperlane_jumps: Option<Bounds>,
}

/// A statement as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RawStatement {
    pub key: String,
    /// The whole statement, key included.
    pub text: String,
    /// The statements inside it that this reader models where they are written
    /// unconditionally, such as an `add_deposit` under an `if`.
    pub modelled: u32,
    /// Where it is written: the inline script's file when it was read from one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub at: Option<SourceLine>,
}

/// A line of a file, from 1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SourceLine {
    /// The file's absolute path.
    pub file: String,
    pub line: u32,
    /// The last line of the block that starts on `line`, where it ends on a later line of the
    /// same file; `None` for a statement on one line, and wherever only its start is given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub last: Option<u32>,
}

/// An `inline_script` whose text was read in place of the call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct InlineScriptUse {
    /// Its `script`, the path under `common/inline_scripts` without `.txt`.
    pub script: String,
    /// The keys its text writes at the top level, in order, each once.
    pub keys: Vec<String>,
    /// Its file, at its first statement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub at: Option<SourceLine>,
}

/// A value written as an `@variable`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VariableUse {
    /// The key it is the value of, its block's key before a dot when it is a bound
    /// (`size.min`).
    pub key: String,
    /// As written, `@` included.
    pub variable: String,
    /// Where the variable is defined; `None` when no file defines it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub at: Option<SourceLine>,
}

/// What a scenario's initializer says of a megastructure or starbase it places.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StructureSpawn {
    /// Where its `spawn_megastructure` or `create_starbase` is written: the scripted effect's
    /// or inline script's file when it was read from one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub at: Option<SourceLine>,
    /// `false` when the game may not place it: it is written under an `if`, a `random_list` or
    /// a loop, or in a body the game may not spawn.
    pub always: bool,
    /// How the game decides where it stands.
    pub place: SpawnPlace,
    /// Its `owner` as written, when that names no territory of the scenario.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub owner_written: Option<String>,
    pub origin: RowOrigin,
}

/// How the game decides where a scenario's megastructure or starbase stands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum SpawnPlace {
    /// No position written: the system's centre.
    Centre,
    /// `orbit_distance` and `orbit_angle` about the centre, as written. The game turns the
    /// angle on from 180°, as it does a body's. A range is drawn when the game starts, and the
    /// row's point is its midpoint.
    Orbit { distance: Bounds, angle: Bounds },
    /// `planet = …`: tied to that body, standing where it is drawn.
    Body { body: u32 },
    /// `coords_from = …`: at that body's point, not tied to it.
    NearBody { body: u32 },
    /// `random_pos = yes`: the game picks the point. A gateway lands at a random distance
    /// between the system's inner and outer radius, `distance`, and the row's point is its
    /// midpoint. `None` for a relay, whose point is the ring the editor adds a relay on.
    Random {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        distance: Option<Bounds>,
    },
    /// The system's main starbase, beside its star at (a, −a), a = 11.7 + 0.33 × the star's
    /// size. A ranged size is drawn when the game starts, and the row's point takes its
    /// midpoint.
    Starbase { star_size: Bounds },
    /// The body it stands at is one the initializer does not save, such as one an event
    /// saves, or the star's size is not known: the row has no point.
    Unknown { written: String },
}
