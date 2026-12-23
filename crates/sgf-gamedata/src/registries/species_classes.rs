//! `common/species_classes`: which archetype, such as `MACHINE`, a species' class makes it, and
//! how old its new leaders are and whether they have genders.

use crate::install::script::{Def, whole};
use crate::registries::registry::{FromDef, Registry};
use crate::rng::Rng;

pub type SpeciesClasses = Registry<SpeciesClassDef>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeciesClassDef {
    pub archetype: Option<String>,
    /// `trait`: the one each of its species has, which the game puts back on a species without it.
    pub own_trait: Option<String>,
    pub leader_ages: Option<LeaderAges>,
    /// False for a class that writes `gender = no`.
    pub gendered: bool,
    /// A new species may be rolled of it whatever the game's DLC and settings: it writes neither
    /// `playable` nor `randomized`, or a plain `yes` for them.
    pub randomized: bool,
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

    /// One of these ages. The game says it draws one on a bell curve and not which, so this one
    /// is a guess.
    pub(crate) fn draw(self, rng: &mut Rng) -> u32 {
        let mut one = || rng.int(self.min.into(), self.max.into());
        u32::try_from(i64::midpoint(one(), one())).unwrap_or(self.min)
    }
}

impl FromDef for SpeciesClassDef {
    const DIR: &'static str = "common/species_classes";

    fn read(_key: String, def: &Def) -> Self {
        Self {
            archetype: def.scalar("archetype").map(str::to_owned),
            own_trait: def.scalar("trait").map(str::to_owned),
            leader_ages: LeaderAges::read(def),
            gendered: def.scalar("gender") != Some("no"),
            randomized: ["playable", "randomized"].iter().all(|key| {
                let said = def.node.find(key, &def.src);
                said.is_none_or(|said| said.scalar_str(&def.src) == Some("yes"))
            }),
        }
    }
}
