//! What a habitat and a megastructure row that stood in a save before are written again with,
//! beside what the game's effects give a new one.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ops::{GivenName, NewModifier};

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
