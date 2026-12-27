//! What the ops on stars, planets and moons take.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[cfg(doc)]
use crate::ops::Op;
use crate::projections::name::{NameTemplate, literal};
use crate::views::OrbitPlacement;

/// One star body's new planet class in [`Op::SetStarClass`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct StarBody {
    pub body: u32,
    pub class: String,
}

/// The body [`Op::AddBody`] writes, every value chosen by the caller.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewBody {
    /// `pc_desert`, `pc_gas_giant`, …
    pub class: String,
    pub size: u32,
    /// The planet a moon orbits; `None` for a planet of the system's centre.
    #[serde(default)]
    pub moon_of: Option<u32>,
    #[serde(default)]
    pub naming: BodyNaming,
    /// Deposit keys, `d_minerals_2`, …
    #[serde(default)]
    pub deposits: Vec<String>,
    /// Drawn with a ring around it. A moon is refused one.
    #[serde(default)]
    pub ring: bool,
    /// Which of the class's models the game draws; the first when `None`.
    #[serde(default)]
    pub entity: Option<u32>,
    /// The model the game draws in place of the class's own.
    #[serde(default)]
    pub entity_name: Option<String>,
    /// The landscape shown in place of the class's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub picture: Option<String>,
    #[serde(default)]
    pub modifiers: Vec<NewModifier>,
    /// Only a planet of the system's centre has them.
    #[serde(default)]
    pub moons: Vec<NewMoon>,
}

/// How a [`NewBody`] is named.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum BodyNaming {
    /// After its siblings: a planet takes the numeral after the system's highest, a moon the
    /// letter after its planet's highest.
    #[default]
    Numbered,
    /// From the save's pool of asteroid names, and left out of the numbering. An asteroid has
    /// no moons and is no moon.
    Asteroid,
    Named(GivenName),
}

/// A name a body is written with as it is given.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct GivenName {
    pub name: BodyName,
    /// The name is written with the fixed-name bit of `binary_flags`, which the game sets on
    /// a name some layouts fix and not on others.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub fixed: bool,
}

impl GivenName {
    /// The localisation key a layout fixes a name with, `NAME_Vermilion`.
    pub fn fixed(key: impl Into<String>) -> Self {
        Self {
            name: BodyName::Fixed(key.into()),
            fixed: true,
        }
    }
}

/// The name a [`GivenName`] holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum BodyName {
    /// A name as typed, written `{ key="<name>" literal=yes }`.
    Typed(String),
    /// A localisation key written as it stands, `NAME_Vermilion`.
    Fixed(String),
}

impl BodyName {
    /// The name or the key.
    pub fn text(&self) -> &str {
        match self {
            Self::Typed(text) | Self::Fixed(text) => text,
        }
    }

    /// The name as an entry holds it.
    pub(crate) fn written(&self) -> NameTemplate {
        match self {
            Self::Typed(typed) => literal(typed),
            Self::Fixed(key) => NameTemplate::plain(key),
        }
    }
}

/// One modifier of a [`NewBody`], as [`Op::AddBodyModifier`] takes it: a `timed_modifier`
/// item per entry of `days`, and with `feature` a `planet_modifier` line.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct NewModifier {
    pub modifier: String,
    pub days: Vec<i32>,
    /// How many times over each item holds the modifier, or what part of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub multiplier: Option<f64>,
    #[serde(default)]
    pub feature: Option<String>,
}

impl NewModifier {
    /// `modifier` for ever.
    pub fn permanent(modifier: impl Into<String>) -> Self {
        Self {
            modifier: modifier.into(),
            days: vec![-1],
            multiplier: None,
            feature: None,
        }
    }
}

/// A planet flag [`Op::AddBodyModifier`] sets beside its modifier and
/// [`Op::RemoveBodyModifier`] takes off with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct PlanetFlag {
    pub flag: String,
}

/// A moon of a [`NewBody`], placed about it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewMoon {
    pub spec: MoonSpec,
    pub at: OrbitPlacement,
}

/// The body a [`NewMoon`] writes: a [`NewBody`] without what a moon may not have, a ring,
/// moons or a place in the asteroid pool.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MoonSpec {
    pub class: String,
    pub size: u32,
    /// `None` letters it after its planet's moons.
    #[serde(default)]
    pub name: Option<GivenName>,
    #[serde(default)]
    pub deposits: Vec<String>,
    #[serde(default)]
    pub entity: Option<u32>,
    #[serde(default)]
    pub entity_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub picture: Option<String>,
    #[serde(default)]
    pub modifiers: Vec<NewModifier>,
}

/// The body [`Op::SetBodyParent`] makes a body orbit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum Parent {
    /// The system's centre: the body becomes a planet of it.
    Centre,
    /// Another body of the system: a planet of it when it is a star, a moon otherwise.
    Body(u32),
}

impl Parent {
    pub fn body(self) -> Option<u32> {
        match self {
            Self::Centre => None,
            Self::Body(id) => Some(id),
        }
    }
}

impl From<Option<u32>> for Parent {
    fn from(parent: Option<u32>) -> Self {
        parent.map_or(Self::Centre, Self::Body)
    }
}
