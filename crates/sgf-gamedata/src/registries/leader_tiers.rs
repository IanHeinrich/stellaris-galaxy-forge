//! `common/leader_tiers`: how renowned a leader is, from an ordinary one to a legendary
//! paragon.

use crate::install::script::{Def, whole};
use crate::registries::registry::{FromDef, InOrder};

pub type LeaderTiers = InOrder<LeaderTierDef>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaderTierDef {
    pub key: String,
    pub tier: u32,
}

impl FromDef for LeaderTierDef {
    const DIR: &'static str = "common/leader_tiers";

    fn read(key: String, def: &Def) -> Self {
        Self {
            key,
            tier: def.number("tier").map_or(1, whole),
        }
    }
}
