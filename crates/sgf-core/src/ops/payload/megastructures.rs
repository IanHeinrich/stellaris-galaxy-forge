//! What the ops on megastructures, habitats and ring worlds take, with what a type's build leaves
//! and its dismantle takes back.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[cfg(doc)]
use crate::ops::Op;
use crate::ops::{BuiltName, KeptHabitat};
use crate::projections::name::NameTemplate;
use crate::views::OrbitPlacement;

/// The habitat [`Op::AddHabitat`] writes, as the install's habitat effect makes it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct NewHabitat {
    /// `pc_habitat`, `HABITAT_PLANET_NAME`, orbiting the body it is added round.
    #[serde(flatten)]
    pub planet: NewPlanet,
    /// The variable of the name that the system's name fills in,
    /// `prev.solar_system.GetName`; `None` for a name with none.
    #[serde(default)]
    pub system_name: Option<String>,
    /// The orbital a restored Habitat Central Complex leaves round the same body.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub orbital: Option<HabitatOrbital>,
    /// What it has when it stood in a save before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub kept: Option<KeptHabitat>,
}

/// The finished `megastructures` row [`Op::AddHabitat`] writes round the habitat's body, as
/// the game's `spawn_orbital_effect` leaves one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct HabitatOrbital {
    /// `habitat_major_orbital`.
    pub kind: String,
    /// The country that owns it, whose graphical culture it takes; `None` for none.
    #[serde(default)]
    pub owner: Option<u32>,
    /// The graphical culture it is drawn in, in place of its owner's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub culture: Option<String>,
    /// The localisation key of its name, `TARGET_ORBITAL_NAME`; `None` for no name.
    #[serde(default)]
    pub name: Option<String>,
    /// The variable of the name that the system's name fills in, `prevprev.GetName`;
    /// `None` for a name with none.
    #[serde(default)]
    pub system_name: Option<String>,
}

/// The ring world [`Op::AddRingWorld`] writes, as the install's build chain lays one out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewRingWorld {
    /// Each quadrant in the order its row was spawned: A to D for the game's ring world.
    pub quadrants: Vec<RingQuadrant>,
    /// The system flags the chain leaves, in the order it sets them: `ring_world_built`, and
    /// `ring_section_1` to `ring_section_3` while some sections stand unfinished.
    pub system_flags: Vec<String>,
    /// The system variables the chain leaves: Gigastructural Engineering's count of finished
    /// sections, `ring_segments`.
    #[serde(default)]
    pub system_variables: Vec<ScriptVariable>,
    /// The planet flags the chain leaves on the star: `has_megastructure` under
    /// Gigastructural Engineering, none in the base game.
    #[serde(default)]
    pub star_flags: Vec<String>,
}

/// A script variable of a system or an empire, and its value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ScriptVariable {
    pub name: String,
    pub value: f64,
}

/// One section of a [`NewRingWorld`] at its stage, with what the install leaves there.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "stage", rename_all = "snake_case")]
pub enum RingQuadrant {
    /// Built: its planets, tech, seam and habitable section.
    Finished { segments: Vec<RingSegment> },
    /// A ruin built again: its planets, laid out mirrored.
    Restored { segments: Vec<RingSegment> },
    /// Ruined as the game's `set_ruined_megastructure` ruins a section: its damaged planets.
    Damaged { segments: Vec<RingSegment> },
    /// A frame section waiting to be built: its row.
    Frame { row: RingRow },
    /// A ruined section: its row.
    Ruined { row: RingRow },
}

/// A planet of a [`RingQuadrant`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RingSegment {
    /// `pc_ringworld_habitable`, `NAME_Habitable_Section_A`, about the system's centre.
    #[serde(flatten)]
    pub planet: NewPlanet,
    /// It shows the ring's megastructure icon: `trigger_megastructure_icon = yes`.
    #[serde(default)]
    pub megastructure_icon: bool,
}

/// A planet a build effect spawns finished, as [`Op::AddHabitat`], [`Op::AddRingWorld`] and
/// [`Op::AddMegastructure`] write one: its class, size and place, its name key, and the
/// model, planet flags and timed modifiers the effect gives it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct NewPlanet {
    pub class: String,
    pub size: u32,
    /// Its distance from what it orbits, and its save angle about it.
    pub at: OrbitPlacement,
    /// The localisation key of its name.
    pub name: String,
    /// The model drawn in place of the class's own,
    /// `mammalian_01_habitat_phase_03_entity`.
    #[serde(default)]
    pub model: Option<String>,
    /// Its planet flags, in the order they are set: `megastructure`, `habitat`.
    pub flags: Vec<String>,
    /// Its timed modifiers, in the order they are added.
    #[serde(default)]
    pub modifiers: Vec<TimedModifier>,
}

/// A timed modifier, as the game's `add_modifier` gives it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct TimedModifier {
    pub modifier: String,
    /// How many days it lasts; `None` for no end.
    #[serde(default)]
    pub days: Option<u32>,
}

impl TimedModifier {
    /// The `days` a save holds for it: `-1` for no end.
    pub(crate) fn written_days(&self) -> i32 {
        self.days
            .map_or(-1, |days| i32::try_from(days).unwrap_or(i32::MAX))
    }
}

/// The `megastructures` row of a [`RingQuadrant`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RingRow {
    /// `ring_world_2`.
    pub kind: String,
    /// Its distance from the system's centre and its save angle.
    pub at: OrbitPlacement,
    /// The name key, `NAME_Ring_Section_A`; a ruin has none.
    #[serde(default)]
    pub name: Option<String>,
    /// The row takes the ring's owner.
    pub owned: bool,
    /// The graphical culture it is drawn in; `None` for none.
    #[serde(default)]
    pub culture: Option<String>,
}

/// Where a `megastructures` row stands: what [`Op::MoveMegastructure`] moves it to, and the
/// place a [`NewMegastructurePlace`] adds it at.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "place", rename_all = "snake_case")]
pub enum MegastructurePlace {
    /// On or around a body of the system, at the body's point.
    Body { body: u32 },
    /// Tied to a body of the system, standing at a point of its own about the star, as the
    /// row stores it.
    Beside { body: u32, x: f64, y: f64 },
    /// The row's own point about the star, as the row stores it.
    Free { x: f64, y: f64 },
}

/// The row [`Op::AddMegastructure`] writes, finished.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewMegastructure {
    /// Its type, `think_tank_3`.
    pub kind: String,
    /// The row's name, written first as the game writes one, for a type the game names, such as
    /// an orbital.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub name: Option<NameTemplate>,
    /// A name built as the row is written, in place of `name`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub built_name: Option<BuiltName>,
    pub at: NewMegastructurePlace,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub owner: Option<u32>,
    /// The graphical culture it is drawn in, in place of its owner's: what a row with no owner
    /// needs when its model is only defined per culture.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub culture: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bypass: Option<NewBypass>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub construction: Option<MegastructureConstruction>,
    /// The planet its completion spawns round the body it stands at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub planet: Option<NewPlanet>,
    /// How many effects of the type's construction the caller could not tell apply and
    /// left out of `construction`; the description says so.
    #[serde(default, skip_serializing_if = "is_zero")]
    #[ts(optional, as = "Option<u32>")]
    pub left_out: u32,
}

/// Where [`Op::AddMegastructure`] puts its row: a [`MegastructurePlace`], and on or beside a
/// body, what the type leaves on that body.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "place", rename_all = "snake_case")]
pub enum NewMegastructurePlace {
    /// On or around a body of the system, at the body's point.
    Body {
        body: u32,
        /// The planet flags the body gets, in order, each one a megastructure leaves, and
        /// each dated the save's date but `ruined_orbital_ring_planet`, which is dated day one.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[ts(optional, as = "Option<Vec<String>>")]
        body_flags: Vec<String>,
        /// The type is built only around a star: a body that is not one is refused.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        #[ts(optional, as = "Option<bool>")]
        star_only: bool,
    },
    /// Tied to a body of the system, standing at a point of its own about the star.
    Beside {
        body: u32,
        x: f64,
        y: f64,
        /// As [`Self::Body`]'s.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[ts(optional, as = "Option<Vec<String>>")]
        body_flags: Vec<String>,
        /// As [`Self::Body`]'s.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        #[ts(optional, as = "Option<bool>")]
        star_only: bool,
    },
    /// The row's own point about the star.
    Free { x: f64, y: f64 },
}

impl NewMegastructurePlace {
    /// Where the row stands, without what it leaves on its body.
    pub fn place(&self) -> MegastructurePlace {
        match *self {
            Self::Body { body, .. } => MegastructurePlace::Body { body },
            Self::Beside { body, x, y, .. } => MegastructurePlace::Beside { body, x, y },
            Self::Free { x, y } => MegastructurePlace::Free { x, y },
        }
    }
}

impl Default for NewMegastructurePlace {
    fn default() -> Self {
        Self::Free { x: 0.0, y: 0.0 }
    }
}

/// A place with nothing left on its body.
impl From<MegastructurePlace> for NewMegastructurePlace {
    fn from(place: MegastructurePlace) -> Self {
        match place {
            MegastructurePlace::Body { body } => Self::Body {
                body,
                body_flags: Vec::new(),
                star_only: false,
            },
            MegastructurePlace::Beside { body, x, y } => Self::Beside {
                body,
                x,
                y,
                body_flags: Vec::new(),
                star_only: false,
            },
            MegastructurePlace::Free { x, y } => Self::Free { x, y },
        }
    }
}

/// The `bypasses` row [`Op::AddMegastructure`] writes for its row: its `common/bypass`
/// type, `gateway` or `relay_bypass`, and whether it is open.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct NewBypass {
    pub kind: String,
    pub active: bool,
}

/// What a megastructure's construction adds to its system and owner, as
/// [`Op::AddMegastructure`] writes it: the build chain of its type, up to its stage,
/// replayed against the system it is added to.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MegastructureConstruction {
    pub modifiers: Vec<ConstructionModifier>,
    pub deposits: Vec<ConstructionDeposit>,
    pub variables: Vec<VariableStep>,
}

impl MegastructureConstruction {
    pub fn is_empty(&self) -> bool {
        self.modifiers.is_empty() && self.deposits.is_empty() && self.variables.is_empty()
    }

    /// Whether it gives body `body` a modifier or a deposit.
    pub(crate) fn names(&self, body: u32) -> bool {
        let on = ModifierHost::Body { body };
        self.modifiers.iter().any(|item| item.on == on)
            || self.deposits.iter().any(|deposit| deposit.body == body)
    }

    /// Take out what it gives body `body`.
    pub(crate) fn leave_body(&mut self, body: u32) {
        let on = ModifierHost::Body { body };
        self.modifiers.retain(|item| item.on != on);
        self.deposits.retain(|deposit| deposit.body != body);
    }
}

/// A timed modifier a construction gives its system or one of the system's bodies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ConstructionModifier {
    pub on: ModifierHost,
    #[serde(flatten)]
    pub timed: TimedModifier,
}

/// The entity a [`ConstructionModifier`] is written on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "host", rename_all = "snake_case")]
pub enum ModifierHost {
    System,
    Body { body: u32 },
}

/// A deposit a construction adds to a body of its system.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ConstructionDeposit {
    pub body: u32,
    pub kind: String,
}

/// One owner variable a construction raises or a dismantle lowers, and by how much.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VariableStep {
    pub variable: String,
    pub by: u32,
}

/// What a megastructure type's dismantle takes back, read from the install's
/// `on_dismantle_complete` and the scripted effects it calls: what [`Op::DeleteMegastructure`]
/// takes back with a row.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MegastructureDismantle {
    /// The modifiers it removes, `orbital_arc_furnace_4_mod`.
    pub modifiers: Vec<String>,
    /// The deposit types it removes, `d_arc_furnace_4`.
    pub deposits: Vec<String>,
    /// The variables it lowers on the owner, `arc_furnace_counter`.
    pub variables: Vec<VariableStep>,
}

impl MegastructureDismantle {
    pub fn is_empty(&self) -> bool {
        self.modifiers.is_empty() && self.deposits.is_empty() && self.variables.is_empty()
    }
}

/// What a megastructure type's build leaves on the body it stands at, read from the install.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MegastructureMarks {
    /// The planet flags its build chain sets on the body, in order, `has_orbital`.
    pub flags: Vec<String>,
    /// Its build chain gives the body the model
    /// [`FURNACE_ENTITY`](crate::ops::rules::FURNACE_ENTITY).
    pub furnace_model: bool,
    /// The star flags its build chain leaves on its system, `conduit_excluded`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub system_flags: Vec<String>,
    /// The flags its build chain leaves on its owner, `built_dyson_sphere_swarm`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub country_flags: Vec<String>,
    /// The timed modifiers its build chain leaves on its body or system, `dyson_swarm_3_mod`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub modifiers: Vec<String>,
}

/// What each megastructure type an op meets leaves on its body, by type, read from the install:
/// what [`Op::DeleteMegastructure`] and [`Op::MoveMegastructure`] take off a body other rows share,
/// or carry onto one, and what [`Op::SetMegastructureType`] keeps for the rows that share its body,
/// its system or its owner. A type it does not hold is unknown, and the op keeps every mark on a
/// shared body for it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BodyMarks(pub std::collections::BTreeMap<String, MegastructureMarks>);

impl BodyMarks {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// What a row of type `kind` leaves; `None` for a type this holds nothing of.
    pub fn of(&self, kind: &str) -> Option<&MegastructureMarks> {
        self.0.get(kind)
    }
}

/// What a megastructure type's build leaves beyond its row, read from the install: what
/// [`Op::SetMegastructureType`] takes off for the row's old type and writes for its new one.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MegastructureLeaves {
    /// The planet flags of the body it stands at, `has_megastructure`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub body_flags: Vec<String>,
    /// The star flags of its system, `conduit_excluded`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub system_flags: Vec<String>,
    /// The flags of its owner, `built_dyson_sphere`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub country_flags: Vec<String>,
    /// The timed modifiers on its system and the system's bodies, `dyson_swarm_3_mod`, and the
    /// owner variables it raises, `dyson_swarm_counter`.
    #[serde(default, skip_serializing_if = "MegastructureConstruction::is_empty")]
    #[ts(optional, as = "Option<MegastructureConstruction>")]
    pub construction: MegastructureConstruction,
}

impl MegastructureLeaves {
    pub fn is_empty(&self) -> bool {
        self.body_flags.is_empty()
            && self.system_flags.is_empty()
            && self.country_flags.is_empty()
            && self.construction.is_empty()
    }
}

/// The system flags a ring world of one size leaves, and the radius its build chain lays its
/// sections out at, read from the install: what [`Op::DeleteRingWorld`] clears for a ring
/// standing there.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RingFlags {
    pub radius: f64,
    pub flags: Vec<String>,
    /// What the flags naming the ring's sections start with, the rest of each digits, as
    /// `ring_` names `ring_05`: the flags a ring takes in turn, which the delete of a
    /// system's last ring clears whichever ring set them.
    #[serde(default)]
    pub sections: Vec<String>,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}
