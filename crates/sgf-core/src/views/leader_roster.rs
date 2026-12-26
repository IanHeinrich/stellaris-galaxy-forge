//! An empire's leaders coming and going: the ones it may hire, and what a new one is made of.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::date::GameDate;
use crate::views::leaders::LeaderView;

#[cfg(doc)]
use crate::ops::NewLeader;
use crate::ops::NewParagon;

/// The leaders an empire may hire, as its pool lists them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LeaderCandidates {
    pub leaders: Vec<LeaderView>,
    /// The day the game last rolled the pool: the latest `date_added` of its leaders. The save
    /// does not hold the day of the next roll, which the game's `LEADER_POOL_REFRESH_TIME`
    /// counts from this one.
    pub rolled: Option<GameDate>,
}

/// An event left waiting on an empire, which the game fires itself once its days have passed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PendingEvent {
    pub event: String,
    pub days: u32,
}

/// The story hiring a paragon starts in the game, and whether adding them starts it too.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum ParagonStory {
    None,
    /// Hiring them starts one, which adding them does not.
    NotStarted,
    /// Adding them has pre-sapients appear on the empire's capital.
    Sero,
    /// Adding them starts a quest, and the game won't let them be dismissed until it ends.
    Seralune,
}

/// The species of a paragon.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ParagonSpecies {
    /// One made for them.
    New(NewSpecies),
    /// Row `species` of the save's `species_db`.
    Held { species: u32 },
}

impl Default for ParagonSpecies {
    fn default() -> Self {
        Self::New(NewSpecies::default())
    }
}

/// The row of `species_db` made for a paragon.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewSpecies {
    pub class: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub name_list: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub traits: Vec<String>,
}

/// What tells a paragon from other leaders in a save, for
/// [`get_paragon_presence`](crate::entity::get_paragon_presence). Those read from the
/// scripts leave out an `event_target` of their [`NewParagon`] that the game saves on the template
/// it copies them from, because in its saves that names someone else.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ParagonHints {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub event_target: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub flags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub custom_description: Option<String>,
}

impl From<&NewParagon> for ParagonHints {
    fn from(paragon: &NewParagon) -> Self {
        Self {
            event_target: paragon.event_target.clone(),
            flags: paragon.flags.clone(),
            custom_description: paragon.custom_description.clone(),
        }
    }
}

/// Where a save has a paragon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ParagonPresence {
    /// Leader `leader` of country `country`.
    Alive { country: u32, leader: u32 },
    /// They served an empire and died or left it.
    Gone,
    /// Nothing says any empire had them. The game may have made them to offer.
    Absent,
}

/// What a leader comes from: the save's `background_planet`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LeaderBackground {
    Planet { planet: u32 },
    Ship { ship: u32 },
}

/// What the save says of a new leader of an empire, for a [`NewLeader`] to start from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewLeaderDefaults {
    /// The species that founded the empire, else its ruler's.
    pub species: u32,
    /// The species' portrait, which may name a group of them.
    pub portrait: String,
    /// The key of the species' name list.
    pub name_list: Option<String>,
    /// The species' `gender`: `not_set` when its leaders are of either, `indeterminable` when
    /// they have none, else the one all have.
    pub gender: Option<String>,
    /// The ruler's.
    pub ethic: Option<String>,
    /// The planet of the empire's capital, or the arkship it stands on.
    pub background: Option<LeaderBackground>,
    /// Whether the save's version writes a leader's `background_stratum`.
    pub stratum: bool,
}

/// Where a new leader of an empire comes from, for the game's definitions to draw one from.
#[derive(Debug, Clone, PartialEq)]
pub struct NewLeaderOrigin {
    pub defaults: NewLeaderDefaults,
    /// The species' `class`, such as `HUM`.
    pub species_class: Option<String>,
    /// The species' traits, in file order.
    pub species_traits: Vec<String>,
    /// The groups of the species' pops on every colony the empire owns and controls; none in a
    /// 3.x save.
    pub pops: Vec<OriginPops>,
}

/// A group of pops a new leader may come from.
#[derive(Debug, Clone, PartialEq)]
pub struct OriginPops {
    /// What their colony is on.
    pub background: Option<LeaderBackground>,
    /// Its `category`, such as `specialist`.
    pub stratum: Option<String>,
    pub size: f64,
    /// The ethics its pops hold, each with how many do.
    pub ethics: Vec<(String, f64)>,
    /// The jobs its pops work, each with how many do.
    pub jobs: Vec<(String, f64)>,
}
