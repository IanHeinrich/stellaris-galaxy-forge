//! An empire's leaders as its page lists them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::date::GameDate;
use crate::projections::name::NameTemplate;

/// One living leader an empire owns. Classes, traits and the like are the save's own keys.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LeaderView {
    pub id: u32,
    /// A 3.x `first_name` and `second_name` read as the two variables of a 4.x `%LEADER_2%`.
    pub name: NameTemplate,
    /// Whether [`Op::RenameLeader`](crate::ops::Op::RenameLeader) can write this name: it holds
    /// `full_names`, and so does the copy in its `design`. A 3.4 one does not.
    pub renamable: bool,
    pub class: String,
    /// `None` in a 3.x save.
    pub tier: Option<String>,
    pub level: u32,
    /// Experience gained since the leader reached `level`.
    pub experience: f64,
    /// The age on the save's date, not the `age` the save stores.
    pub age: u32,
    /// Whether the leader by themselves never dies of old age, which
    /// [`Op::SetLeaderImmortal`](crate::ops::Op::SetLeaderImmortal) sets.
    pub immortal: bool,
    /// The trait of the leader or their species that makes them immortal whatever `immortal` says,
    /// which sgf-gamedata resolves from the install; `None` without game data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub immortal_trait: Option<String>,
    /// `None` in a 3.4 save, which keeps no `recruitment_date`.
    pub hired: Option<GameDate>,
    /// In file order; in a 3.x save that keeps them by role, those of the leader's class.
    pub traits: Vec<String>,
    /// The trait picks waiting for the player in the game.
    pub trait_picks: u32,
    pub portrait: String,
    pub gender: Option<String>,
    pub species: Option<u32>,
    /// The look a leader made in the empire creator was given, and a paragon's.
    pub design: Option<LeaderDesign>,
    pub ruler: bool,
    pub heir: bool,
    /// The type of the council seat the leader holds, such as `councilor_defense`.
    pub council_seat: Option<String>,
    pub posting: Option<LeaderPosting>,
    /// The names in the leader's `flags`, in file order.
    pub flags: Vec<String>,
    /// The leader's portrait, which sgf-gamedata resolves from the install; `None` without game
    /// data, and for a leader with no portrait to draw.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub face: Option<LeaderFace>,
}

/// A leader's portrait as it is drawn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LeaderFace {
    /// A `portrait:` texture key.
    pub key: String,
    /// Whether the save and the install settle the whole portrait. When they do not, the game
    /// picks among several and this is one of them.
    pub exact: bool,
}

/// What the install needs to tell an empire's leaders' looks and immortality, beside what each
/// [`LeaderView`] says.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeaderEmpire {
    /// `government.type`, such as `gov_star_empire`.
    pub government: Option<String>,
    pub authority: Option<String>,
    /// The `class` of each species its leaders are of, by the species' id.
    pub species_classes: BTreeMap<u32, String>,
    /// The traits of each of those species, in file order.
    pub species_traits: BTreeMap<u32, Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LeaderDesign {
    /// One portrait, where the leader's own `portrait` may name a group of them.
    pub portrait: String,
    pub texture: Option<u32>,
    /// The hair or other attachment, which a 3.4 save writes as `hair`.
    pub attachment: Option<u32>,
    pub clothes: Option<u32>,
}

/// Where a leader is assigned: the save's `location`, with the planet or the arkship a colony
/// stands on in place of the colony a 4.x governor's names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LeaderPosting {
    /// The `type` as the save writes it: `ship`, `planet`, `army`, `empire`, `federation`, …
    pub kind: String,
    /// `None` for the null id, which the galactic community's envoys have, and for a colony the
    /// save does not hold.
    pub id: Option<u32>,
    /// The name of a ship, a planet, an army or an empire.
    pub name: Option<NameTemplate>,
}
