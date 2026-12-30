//! What a habitat, a ring world section and a megastructure row that stood in a save before are
//! written again with, beside what the game's effects give a new one.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ops::{BodyName, GivenName, NewModifier};

/// What a habitat kept from a save has beside its planet. One with it stands at its own angle,
/// whatever orbits its body already.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct KeptHabitat {
    /// Its own name, in place of the one built from the system's.
    #[serde(default)]
    pub name: Option<GivenName>,
    #[serde(default)]
    pub deposits: Vec<String>,
    /// Its timed modifiers and planet features.
    #[serde(default)]
    pub modifiers: Vec<NewModifier>,
}

/// A section of a ring world kept from a save, about the system's centre, with no colony and no
/// owner. No section is tied to another or to a row, so each stands for itself.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct KeptSection {
    /// `pc_ringworld_habitable`, `pc_ringworld_seam_damaged`, `pc_shattered_ring_habitable`.
    pub class: String,
    pub size: u32,
    /// Its distance from the centre, above 0.
    pub orbit: f64,
    /// Degrees.
    pub angle: f64,
    /// `None` for one the game names from its system, which is written as a plain ring section.
    #[serde(default)]
    pub name: Option<GivenName>,
    /// Which of the class's models the game draws.
    #[serde(default)]
    pub entity: u32,
    /// The model of the empire that built it.
    #[serde(default)]
    pub entity_name: Option<String>,
    /// The picture shown in place of its class's.
    #[serde(default)]
    pub picture: Option<String>,
    /// No anomaly is rolled on it.
    #[serde(default)]
    pub prevent_anomaly: bool,
    /// Drawn with a planet's ring around it.
    #[serde(default)]
    pub ring: bool,
    /// It shows the ring world's megastructure icon.
    #[serde(default)]
    pub megastructure_icon: bool,
    /// The planet flags the ring world's build or its layout sets.
    #[serde(default)]
    pub flags: Vec<String>,
    #[serde(default)]
    pub deposits: Vec<String>,
    /// Its timed modifiers and planet features.
    #[serde(default)]
    pub modifiers: Vec<NewModifier>,
}

/// The name of a kept row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(untagged)]
pub enum RowName {
    /// A habitat's orbital, named after what it orbits.
    Built(BuiltName),
    /// Its own, `NAME_Ring_Section_A`.
    Own(BodyName),
}

/// A row's name built from another's, `TARGET_ORBITAL_NAME` with `prevprev.GetName` filled in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct BuiltName {
    pub key: String,
    /// The variable the other name fills in.
    pub variable: String,
    pub after: NamedAfter,
}

/// Whose name a [`BuiltName`] is built from, as it stands when the row is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum NamedAfter {
    /// The body it stands on.
    Body,
    System,
}
