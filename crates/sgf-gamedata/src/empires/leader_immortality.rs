//! Which trait makes a leader immortal whatever their `leader_flags` say.

use sgf_core::views::leaders::{LeaderEmpire, LeaderView};

use crate::GameData;

impl GameData {
    /// Gives each of `leaders`, those of `empire`, the trait with `immortal_leaders = yes` that
    /// they have, or their species.
    pub fn resolve_immortal_leaders(&self, leaders: &mut [LeaderView], empire: &LeaderEmpire) {
        for leader in leaders {
            let species = (leader.species)
                .and_then(|id| empire.species_traits.get(&id))
                .into_iter()
                .flatten();
            leader.immortal_trait = (leader.traits.iter())
                .chain(species)
                .find(|key| self.trait_makes_immortal(key))
                .cloned();
        }
    }

    fn trait_makes_immortal(&self, key: &str) -> bool {
        let leader = (self.leaders.leader_traits.get(key)).map(|def| def.effects.immortal);
        let species =
            || (self.empires.species_traits.get(key)).map(|def| def.effects.told.immortal);
        leader.or_else(species).unwrap_or(false)
    }
}
