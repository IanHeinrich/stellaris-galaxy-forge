//! The examples of the ops on leaders and species.
use sgf_core::ops::Op;

use super::Example;

pub(super) fn examples() -> Vec<Example> {
    vec![
        Example::save(Op::SetLeaderLevel {
            leader: 687_865_873,
            level: 5,
            offer: vec!["leader_trait_resilient".to_owned()],
            top_level: None,
        }),
        Example::save(Op::SetLeaderAge {
            leader: 687_865_873,
            age: 50,
        }),
        Example::save(Op::SetLeaderTier {
            leader: 687_865_873,
            tier: "leader_tier_legendary".to_owned(),
        }),
        Example::save(Op::SetLeaderImmortal {
            leader: 687_865_873,
            immortal: true,
        }),
        Example::save(Op::RenameLeader {
            leader: 687_865_873,
            name: "Ada Lovelace".to_owned(),
        }),
        Example::save(Op::AddLeaderTrait {
            leader: 687_865_873,
            r#trait: "leader_trait_resilient".to_owned(),
            replaces: Vec::new(),
        }),
        Example::save(Op::RemoveLeaderTrait {
            leader: 687_865_873,
            r#trait: "leader_trait_roamer".to_owned(),
        }),
        Example::save(Op::AddSpeciesTrait {
            species: 2_868_903_937,
            r#trait: "trait_intelligent".to_owned(),
        }),
        Example::save(Op::RemoveSpeciesTrait {
            species: 2_868_903_937,
            r#trait: "trait_nomadic".to_owned(),
        }),
        Example::save(Op::RecruitLeader { leader: 16_777_268 }),
        Example::save(Op::AddLeader {
            country: 0,
            leader: Box::new(crate::common::new_leader(2_868_903_937)),
        }),
        Example::save(Op::AddParagon {
            country: 0,
            paragon: Box::new(crate::common::jariden()),
        }),
        Example::save(Op::AddGray { country: 0 }),
        Example::save(Op::RemoveLeader {
            leader: 687_865_873,
        }),
        Example::save(Op::SetLeaderEmpire {
            leader: 687_865_873,
            country: 1,
        }),
    ]
}
