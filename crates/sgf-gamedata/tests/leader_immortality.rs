//! The trait that makes a leader immortal, their own or their species'.

use std::collections::BTreeMap;

use sgf_core::views::leaders::LeaderEmpire;

use crate::common;
use crate::leader_faces::leader;

#[test]
fn a_leader_is_immortal_by_a_trait_of_their_own_or_of_their_species() {
    let (_dir, gd) = common::hand_written(&[(
        "common/traits/00_traits.txt",
        "leader_trait_hive = { leader_trait = yes immortal_leaders = yes }
leader_trait_plain = { leader_trait = yes }
trait_eternal = { cost = 1 immortal_leaders = yes }
trait_brief = { cost = 1 immortal_leaders = no }\n",
    )]);
    let by = |own: &[&str], species: &[&str]| {
        let keys = |list: &[&str]| list.iter().map(|&key| key.to_owned()).collect::<Vec<_>>();
        let mut leaders = [leader(1, "", "official", "male")];
        leaders[0].traits = keys(own);
        let empire = LeaderEmpire {
            species_traits: BTreeMap::from([(7, keys(species))]),
            ..LeaderEmpire::default()
        };
        gd.resolve_immortal_leaders(&mut leaders, &empire);
        let [leader] = leaders;
        leader.immortal_trait
    };
    let told = |key: &str| Some(key.to_owned());
    assert_eq!(by(&["leader_trait_plain"], &["trait_brief"]), None);
    assert_eq!(
        by(&["leader_trait_plain"], &["trait_eternal"]),
        told("trait_eternal")
    );
    assert_eq!(
        by(&["leader_trait_hive"], &["trait_eternal"]),
        told("leader_trait_hive")
    );
}
