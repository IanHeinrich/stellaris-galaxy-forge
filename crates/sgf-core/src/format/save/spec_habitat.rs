//! A habitat a system is added with, as a kept system had it.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::format::save::HABITAT;
use crate::format::save::system_spec::{BodySpec, SpecBody};
use crate::keys;
use crate::ops::{GivenName, KeptHabitat, NewHabitat, NewModifier, NewPlanet};
use crate::projections::geometry::normalised;
use crate::projections::name::{HABITAT_NAME, SYSTEM_NAME_VAR};
use crate::views::OrbitPlacement;

/// What the flag of a habitat's level starts with, and the highest level the game's effects count
/// to.
const LEVEL: &str = "habitat_level_";
const HIGHEST_LEVEL: u32 = 10;

/// A habitat, written finished, with no colony and no owner.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct SpecHabitat {
    /// The body it orbits, which orbits no planet itself.
    pub host: SpecBody,
    /// `pc_habitat`.
    pub class: String,
    pub size: u32,
    /// Its distance from `host`, above 0.
    pub orbit: f64,
    /// Degrees, about `host`.
    pub angle: f64,
    /// The model of the empire that built it, `mammalian_01_habitat_phase_03_entity`.
    #[serde(default)]
    pub entity_name: Option<String>,
    /// Those of [`habitat_flags`] it has.
    #[serde(default)]
    pub flags: Vec<String>,
    #[serde(default)]
    pub deposits: Vec<String>,
    #[serde(default)]
    pub modifiers: Vec<NewModifier>,
    /// A name of its own, which a colony gave it. `None` names it after the system, as the game
    /// names one without a colony.
    #[serde(default)]
    pub name: Option<GivenName>,
}

/// The planet flags that make a planet a habitat and say its level.
pub(crate) fn habitat_flags() -> Vec<String> {
    let levels = (1..=HIGHEST_LEVEL).map(|level| format!("{LEVEL}{level}"));
    [keys::MEGASTRUCTURE, HABITAT]
        .map(str::to_owned)
        .into_iter()
        .chain(levels)
        .collect()
}

impl SpecHabitat {
    /// The habitat `body` is, `body` placed about `host`.
    pub(crate) fn of(host: SpecBody, body: BodySpec) -> Self {
        // An orbit below 0 stands on the far side of what it goes round.
        let far = if body.orbit < 0.0 { 180.0 } else { 0.0 };
        Self {
            host,
            class: body.class,
            size: body.size,
            orbit: body.orbit.abs(),
            angle: normalised(body.angle + far),
            entity_name: body.entity_name,
            flags: body.flags,
            deposits: body.deposits,
            modifiers: body.modifiers,
            name: body.name,
        }
    }

    /// What [`crate::ops::Op::AddHabitat`] writes it from.
    pub(crate) fn as_new(&self) -> NewHabitat {
        NewHabitat {
            planet: NewPlanet {
                class: self.class.clone(),
                size: self.size,
                at: OrbitPlacement {
                    radius: self.orbit,
                    angle: self.angle,
                },
                name: HABITAT_NAME.to_owned(),
                model: self.entity_name.clone(),
                flags: self.flags.clone(),
                modifiers: Vec::new(),
            },
            system_name: Some(SYSTEM_NAME_VAR.to_owned()),
            orbital: None,
            kept: Some(KeptHabitat {
                name: self.name.clone(),
                deposits: self.deposits.clone(),
                modifiers: self.modifiers.clone(),
            }),
        }
    }
}
