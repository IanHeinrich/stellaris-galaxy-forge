//! `common/species_classes`: which archetype, such as `MACHINE`, a species' class makes it.

use crate::install::script::Def;
use crate::registries::registry::{FromDef, Registry};

pub type SpeciesClasses = Registry<SpeciesClassDef>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeciesClassDef {
    pub archetype: Option<String>,
}

impl FromDef for SpeciesClassDef {
    const DIR: &'static str = "common/species_classes";

    fn read(_key: String, def: &Def) -> Self {
        Self {
            archetype: def.scalar("archetype").map(str::to_owned),
        }
    }
}
