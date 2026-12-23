//! `common/species_archetypes`: the kinds of species, such as `MACHINE`, that the classes are of.

use crate::install::script::{Def, list_items};
use crate::registries::registry::{FromDef, Registry};

pub type SpeciesArchetypes = Registry<SpeciesArchetypeDef>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeciesArchetypeDef {
    /// `inherit_traits_from`: the archetypes whose traits it can have as well.
    pub inherits: Vec<String>,
}

impl FromDef for SpeciesArchetypeDef {
    const DIR: &'static str = "common/species_archetypes";

    fn read(_key: String, def: &Def) -> Self {
        Self {
            inherits: list_items(&def.node, "inherit_traits_from", &def.src),
        }
    }
}
