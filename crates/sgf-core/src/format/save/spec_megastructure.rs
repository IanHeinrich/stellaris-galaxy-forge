//! A megastructure a system is added with: one its layout's script spawns, or one a kept system
//! had.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::format::save::system_spec::SpecBody;
use crate::ops::{BuiltName, NewBypass, TimedModifier};

/// A `megastructures` row of type `kind`, written finished, with no owner.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct SpecMegastructure {
    pub kind: String,
    /// The name of a habitat's orbital, built from what it is named after once that is added.
    #[serde(default)]
    pub name: Option<BuiltName>,
    pub at: SpecMegastructurePlace,
    /// The graphical culture it is drawn in; `None` for none.
    #[serde(default)]
    pub culture: Option<String>,
    /// Written after the system's lanes when it is a relay's, which joins the relays they lead to.
    #[serde(default)]
    pub bypass: Option<NewBypass>,
    /// What its construction gave the system.
    #[serde(default)]
    pub system_modifiers: Vec<TimedModifier>,
}

/// Where a [`SpecMegastructure`] stands. A body gets those of `body_flags` it lacks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub enum SpecMegastructurePlace {
    /// On a body of the spec, at its point: a body that is not a star is refused when
    /// `star_only`, which no file holds.
    Body {
        body: SpecBody,
        #[serde(default)]
        body_flags: Vec<String>,
        #[serde(skip)]
        #[ts(skip)]
        star_only: bool,
    },
    /// Tied to a body of the spec, at its own point about the star.
    Beside {
        body: SpecBody,
        x: f64,
        y: f64,
        #[serde(default)]
        body_flags: Vec<String>,
    },
    /// At its own point about the star, tied to no body.
    Free { x: f64, y: f64 },
}

impl SpecMegastructurePlace {
    pub fn body(&self) -> Option<SpecBody> {
        match self {
            Self::Body { body, .. } | Self::Beside { body, .. } => Some(*body),
            Self::Free { .. } => None,
        }
    }

    /// What it leaves on its body; empty for one with none.
    pub fn body_flags(&self) -> &[String] {
        match self {
            Self::Body { body_flags, .. } | Self::Beside { body_flags, .. } => body_flags,
            Self::Free { .. } => &[],
        }
    }

    /// Keep of its body flags those `keep` picks.
    pub fn retain_flags(&mut self, keep: impl FnMut(&String) -> bool) {
        match self {
            Self::Body { body_flags, .. } | Self::Beside { body_flags, .. } => {
                body_flags.retain(keep);
            }
            Self::Free { .. } => {}
        }
    }
}
