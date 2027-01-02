//! What the ops on ring worlds take.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[cfg(doc)]
use crate::ops::Op;
use crate::ops::{KeptSection, NewPlanet};
use crate::views::OrbitPlacement;

/// The ring world [`Op::AddRingWorld`] writes, as the install's build chain lays one out or as it
/// stood in a save.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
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
    /// The sections of a ring that stood in a save before, each at its own point, beside any
    /// quadrants. Its rows are megastructures of their own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<KeptSection>>", optional)]
    pub sections: Vec<KeptSection>,
}

/// A script variable of a system or an empire, and its value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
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

/// What the ring worlds of an install leave besides their planets and rows, whatever stage their
/// sections stand at: what is kept with a ring world, of what its system has.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RingMarks {
    pub system_flags: Vec<String>,
    /// The names of the system variables.
    pub system_variables: Vec<String>,
    /// The planet flags of the star.
    pub star_flags: Vec<String>,
    /// The planet flags of a section.
    pub section_flags: Vec<String>,
}
