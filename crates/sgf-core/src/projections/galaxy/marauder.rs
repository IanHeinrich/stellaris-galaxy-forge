//! What the game's marauder initializers make of a system. A clan is one system carrying
//! `marauder_N_1`, and its two raid bases carry `marauder_N_2` and `marauder_N_3`. The game
//! knows three clans and no more.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// How many clans the game's initializers name.
pub const CLANS: u8 = 3;

pub(crate) const MARAUDER_PREFIX: &str = "marauder_";
const HOME: &str = "1";
const BASES: [&str; 2] = ["2", "3"];

/// What a marauder initializer makes of its system: the clan's home, which spawns the
/// clan, or one of its raid bases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum MarauderRole {
    Home(u8),
    Base(u8),
}

impl MarauderRole {
    pub const fn clan(self) -> u8 {
        match self {
            Self::Home(clan) | Self::Base(clan) => clan,
        }
    }
}

/// The role `initializer` gives a system: `marauder_N_1` is clan N's home and
/// `marauder_N_2` or `_3` one of its bases, for N up to [`CLANS`]. Anything else is no
/// marauder system this editor knows.
pub fn role(initializer: &str) -> Option<MarauderRole> {
    let rest = initializer.strip_prefix(MARAUDER_PREFIX)?;
    let (clan, site) = rest.split_once('_')?;
    let clan: u8 = clan.parse().ok()?;
    if clan == 0 || clan > CLANS {
        return None;
    }
    if site == HOME {
        Some(MarauderRole::Home(clan))
    } else if BASES.contains(&site) {
        Some(MarauderRole::Base(clan))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_role_is_read_from_the_games_initializers_and_from_nothing_else() {
        assert_eq!(role("marauder_1_1"), Some(MarauderRole::Home(1)));
        assert_eq!(role("marauder_2_1"), Some(MarauderRole::Home(2)));
        assert_eq!(role("marauder_3_1"), Some(MarauderRole::Home(3)));
        assert_eq!(role("marauder_1_2"), Some(MarauderRole::Base(1)));
        assert_eq!(role("marauder_3_3"), Some(MarauderRole::Base(3)));
        for other in [
            "",
            "marauder_0_1",
            "marauder_4_1",
            "marauder_1_4",
            "marauder_1",
            "marauder_1_1_1",
            "marauder_x_1",
            "marauder_11",
            "marauder_1_",
            "marauder_system",
            "basic_init_01",
        ] {
            assert_eq!(role(other), None, "{other}");
        }
        assert_eq!(role("marauder_3_1"), Some(MarauderRole::Home(3)));
    }
}
