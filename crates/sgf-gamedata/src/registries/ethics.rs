//! `common/ethics`: what an empire can believe, in the order the files define it.

use std::path::PathBuf;

use crate::install::script::{Def, whole};
use crate::registries::registry::{FromDef, InOrder};

pub type Ethics = InOrder<EthicDef>;

/// The one ethic the game treats as a gestalt consciousness, by its key alone.
const GESTALT: &str = "ethic_gestalt_consciousness";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EthicDef {
    pub key: String,
    /// The points it takes: 1, 2 for a fanatic one and 3 for an absolute one or the gestalt.
    pub cost: u32,
    /// `category`: the axis it stands on. An empire has one ethic of each at most.
    pub axis: String,
    pub regular: Option<String>,
    pub fanatic: Option<String>,
    pub absolute: Option<String>,
    pub gestalt: bool,
    /// The definition file it was read from.
    pub source: PathBuf,
}

impl EthicDef {
    /// Whether it is stronger than a fanatic one, as a fallen empire's can be.
    pub fn is_absolute(&self) -> bool {
        self.absolute.is_none() && self.regular.is_some() && self.fanatic.is_some()
    }
}

impl FromDef for EthicDef {
    const DIR: &'static str = "common/ethics";

    fn read(key: String, def: &Def) -> Self {
        let named = |key: &str| def.scalar(key).map(str::to_owned);
        Self {
            cost: def.number("cost").map_or(1, whole),
            axis: named("category").unwrap_or_default(),
            regular: named("regular_variant"),
            fanatic: named("fanatic_variant"),
            absolute: named("absolute_variant"),
            gestalt: key == GESTALT,
            source: def.file.clone(),
            key,
        }
    }
}
