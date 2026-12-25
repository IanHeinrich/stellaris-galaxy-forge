//! What [`Op::SetBodyClass`] takes: what the install says of each class, and what a colony's
//! districts become.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[cfg(doc)]
use crate::ops::Op;

/// What the install says about one planet class, for [`Op::SetBodyClass`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlanetClassRule {
    pub class: String,
    pub change: ClassChange,
    /// How many models the install numbers for the class, `<model>_01_entity` on; 0 when
    /// it names none.
    pub models: u32,
}

/// Which planets a class may be given to, or taken from, in [`Op::SetBodyClass`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum ClassChange {
    /// None: a star, a ring world's sections no colony settles and the other classes the game
    /// builds or scripts its own way.
    Never,
    /// Any planet, a colony included: a class colonised with the standard district set.
    Any,
    /// A planet with no colony only.
    Uncolonised,
    /// A built world a colony can settle, such as a habitat or a ring world segment, which
    /// changes only to another of its shape, a colony included.
    Structure(StructureWorld),
}

impl ClassChange {
    /// Whether the game builds or scripts the class its own way, so that no ordinary planet
    /// takes it.
    pub fn is_fixed(&self) -> bool {
        matches!(self, Self::Never | Self::Structure(_))
    }
}

/// What two built worlds of the same shape share in [`ClassChange::Structure`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StructureWorld {
    /// The districts a colony of it builds.
    pub district_set: Option<String>,
    /// The model the game draws it with.
    pub model: Option<String>,
}

impl StructureWorld {
    /// Whether the two share a district set or a model.
    pub fn same_shape(&self, other: &Self) -> bool {
        let shared = |a: &Option<String>, b: &Option<String>| a.is_some() && a == b;
        shared(&self.district_set, &other.district_set) || shared(&self.model, &other.model)
    }
}

/// What [`Op::SetBodyClass`] makes of a colony's districts of type `from`: districts of type
/// `to`, or none when `None`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DistrictChange {
    pub from: String,
    pub to: Option<String>,
}
