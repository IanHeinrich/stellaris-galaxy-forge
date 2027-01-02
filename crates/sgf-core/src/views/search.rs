//! What a search answers.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::message::Message;
use crate::projections::name::NameTemplate;

/// What a search hit names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum SearchKind {
    StarType,
    System,
    Country,
    Planet,
    Fleet,
    Nebula,
}

/// Something matching a search query, best first within its kind.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SearchHit {
    pub kind: SearchKind,
    /// The entity's id; for a nebula, its index in `GalaxyView::nebulae`; for a star type,
    /// its place among the galaxy's star types by key.
    pub id: u32,
    /// The name as the save writes it; the UI resolves it with game data.
    pub name: NameTemplate,
    /// The no-game-data stand-in (`NameTemplate::stand_in`); for a star type, its key
    /// without the `sc_` prefix.
    pub name_key: String,
    /// The system to focus: the system itself, the country's capital system, the planet's
    /// or fleet's system; `None` for a nebula, which has its own `x`/`y`, and for a star
    /// type, which lists its systems.
    pub system_id: Option<u32>,
    /// The owning country's name: the system's owner, the fleet's owner; `None` when
    /// nothing owns it. The palette phrases it.
    pub owner: Option<NameTemplate>,
    /// The country's `country_type` key; `Country` hits only.
    pub country_type: Option<String>,
    /// Systems the country owns, the nebula lists, or of the star type; `Country`,
    /// `Nebula` and `StarType` hits.
    pub system_count: Option<u32>,
    /// The planet's class key (`pc_continental`); `Planet` hits only.
    pub planet_class: Option<String>,
    /// Where to pan: the focused system's position, or the nebula's centre. `None` when
    /// nothing locates the hit, such as a country with no capital.
    pub position: Option<[f64; 2]>,
    /// For a system found by what it holds rather than its name, the thing matched: an
    /// initializer or flag key, a special kind (`Enclave`), a guardian fleet, a bypass
    /// (`L-Gate`), or a planet class, localised when the resolver knows it. `None` for a name
    /// match.
    pub matched_on: Option<String>,
    /// When [`Self::matched_on`] is a bypass, its key (`wormhole`, `gateway`, `l_gate`, or
    /// the kind the save names), for the app to label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub matched_bypass: Option<String>,
    /// When [`Self::matched_on`] is a special kind or a guardian, its label, for the app to
    /// show.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub matched_special: Option<Message>,
    /// A star type's class key (`sc_pulsar`), the lowest when the localisation names
    /// several classes alike; `StarType` hits only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub star_class: Option<String>,
    /// Every system of a star type, ascending; `StarType` hits only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub systems: Option<Vec<u32>>,
}

impl SearchHit {
    /// A hit of `kind` named `name`, standing at `position`, with nothing else known.
    pub fn new(kind: SearchKind, id: u32, name: NameTemplate, position: Option<[f64; 2]>) -> Self {
        Self {
            kind,
            id,
            name_key: name.stand_in(),
            name,
            system_id: None,
            owner: None,
            country_type: None,
            system_count: None,
            planet_class: None,
            position,
            matched_on: None,
            matched_bypass: None,
            matched_special: None,
            star_class: None,
            systems: None,
        }
    }
}

/// The hits of one search, and every system a system, planet or fleet match locates.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SearchResult {
    /// At most `limit` of each kind; see [`SearchHit`].
    pub hits: Vec<SearchHit>,
    /// Ascending, without duplicates, and not capped by `limit`; countries, nebulae and
    /// star types add none.
    pub systems: Vec<u32>,
}
