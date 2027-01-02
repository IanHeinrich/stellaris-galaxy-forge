//! What the ops that add a leader take.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ops::ScriptVariable;
use crate::projections::name::NameTemplate;
#[cfg(doc)]
use crate::views::leader_roster::NewLeaderDefaults;
use crate::views::leader_roster::{LeaderBackground, ParagonSpecies, PendingEvent};
use crate::views::leaders::LeaderDesign;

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
