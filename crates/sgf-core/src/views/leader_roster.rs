//! An empire's leaders coming and going: the ones it may hire, and what a new one is made of.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::date::GameDate;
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
