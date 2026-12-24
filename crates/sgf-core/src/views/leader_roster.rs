//! An empire's leaders coming and going: the ones it may hire, and what a new one is made of.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::date::GameDate;
use crate::ops::ScriptVariable;
use crate::projections::name::NameTemplate;
use crate::views::leaders::{LeaderDesign, LeaderView};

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

/// The leader [`Op::AddLeader`](crate::ops::Op::AddLeader) writes. Classes, traits and the like
/// are the game's keys, written as given.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewLeader {
    pub class: String,
    /// The id of a row of `species_db`.
    pub species: u32,
    pub portrait: String,
    /// A typed name is `literal`; a two-part one from a name list has the key `%LEADER_2%` and
    /// the variables `1` and `2`.
    pub name: NameTemplate,
    /// The age on the save's date.
    pub age: u32,
    pub level: u32,
    /// `None` for a species without genders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub gender: Option<String>,
    /// `None` for `leader_tier_default`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tier: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub traits: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ethic: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub job: Option<String>,
    /// The stratum of `job`, which a save has from 4.6: see [`NewLeaderDefaults::stratum`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub background_stratum: Option<String>,
    /// `None` for the null planet, which a paragon has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub background: Option<LeaderBackground>,
    /// Leader flags, each dated the save's date.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub flags: Vec<String>,
    /// The key of a paragon's biography.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub custom_description: Option<String>,
    /// The key of what a paragon says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub custom_catch_phrase: Option<String>,
    /// The exact look, when `portrait` alone leaves the game to pick one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub design: Option<LeaderDesign>,
}

/// The paragon [`Op::AddParagon`](crate::ops::Op::AddParagon) writes: a leader the game's scripts
/// make once, with their species. Keys are the game's, written as given.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewParagon {
    pub class: String,
    pub tier: String,
    pub portrait: String,
    pub name: NameTemplate,
    /// The age on the save's date.
    pub age: u32,
    pub level: u32,
    /// `None` when the script leaves it to the game.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub gender: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub traits: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ethic: Option<String>,
    pub species: ParagonSpecies,
    /// The key of their biography.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub custom_description: Option<String>,
    /// The key of what they say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub custom_catch_phrase: Option<String>,
    /// Never dies of age, and `hide_age` keeps their age from the player.
    #[serde(default)]
    pub immortal: bool,
    /// They never lead a faction or win an election.
    #[serde(default)]
    pub event_leader: bool,
    #[serde(default)]
    pub hide_age: bool,
    /// Flags on the leader, which start their stories.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub flags: Vec<String>,
    /// The global `saved_event_target` that names them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub event_target: Option<String>,
    /// Global flags the script sets, so that the game does not offer them again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub global_flags: Vec<String>,
    /// Flags set on the empire: those that keep the game from starting a story about them by
    /// halves, and those the hire sets beside one of `events` or of `variables`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub country_flags: Vec<String>,
    /// Variables the hire sets on the empire, by which their traits and events count.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<ScriptVariable>>")]
    pub variables: Vec<ScriptVariable>,
    /// Types of deposit the hire adds to the empire's capital.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub capital_deposits: Vec<String>,
    /// Events left waiting on the empire, which start their story.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<PendingEvent>>")]
    pub events: Vec<PendingEvent>,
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
