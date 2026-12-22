//! `common/species_classes`: which archetype, such as `MACHINE`, a species' class makes it, and
//! how old its new leaders are and whether they have genders.

use crate::install::script::{Def, whole};
use crate::registries::registry::{FromDef, Registry};

pub type SpeciesClasses = Registry<SpeciesClassDef>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeciesClassDef {
    pub archetype: Option<String>,
    pub leader_ages: Option<LeaderAges>,
    /// False for a class that writes `gender = no`.
    pub gendered: bool,
}

/// The youngest and the oldest a new leader is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeaderAges {
    pub min: u32,
    pub max: u32,
}

impl LeaderAges {
    /// `leader_age_min` and `leader_age_max` of a species class or a species trait.
    pub(crate) fn read(def: &Def) -> Option<Self> {
        Some(Self {
            min: whole(def.number("leader_age_min")?),
            max: whole(def.number("leader_age_max")?),
        })
    }
}

impl FromDef for SpeciesClassDef {
    const DIR: &'static str = "common/species_classes";

    fn read(_key: String, def: &Def) -> Self {
        Self {
            archetype: def.scalar("archetype").map(str::to_owned),
            leader_ages: LeaderAges::read(def),
            gendered: def.scalar("gender") != Some("no"),
        }
    }
}
