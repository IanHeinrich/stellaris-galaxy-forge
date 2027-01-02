//! What an edit, an undo or a redo answers, and the change log.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Flag, SaveMeta};
use crate::archive;
use crate::entity::views::EntityAddr;
use crate::message::Message;
use crate::ops::switches::KnownProblem;
use crate::projections::galaxy::{
    BypassLink, CountryNode, HeaderField, LGate, Nebula, SystemNode, Wayline, Waystation,
};
use crate::validate::Issue;

/// Systems re-projected by an op; the map replaces its copy of each.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GalaxyDelta {
    pub systems: Vec<SystemNode>,
    /// The whole nebula list, present only when an op changed a `nebula` section; the
    /// map replaces its nebulae and every system's membership. `Some([])` says the
    /// document now holds none, which a bare list could not tell from "unchanged".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nebulae: Option<Vec<Nebula>>,
    /// Systems the document no longer holds; the map drops each.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removed: Vec<u32>,
    /// Systems whose id the edit changed, as `[before, after]`, read together rather than
    /// in turn; `after` is null for a system the edit removed, whose id another system
    /// may now hold. Removing a system added since the save was opened renumbers the ones
    /// added after it down, and an undo numbers them back.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub renumbered: Vec<(u32, Option<u32>)>,
    /// The whole header, present only when an op rewrote a header key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub header: Option<Vec<HeaderField>>,
    /// The whole waystation list, present only when an op changed which waystations a
    /// network holds; the app replaces its list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waystations: Option<Vec<Waystation>>,
    /// The whole wayline list, present only when an op changed which waystations the
    /// galaxy connects; the map replaces the waylines it draws.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waylines: Option<Vec<Wayline>>,
    /// The whole bypass link list, present only when an op changed the galaxy's wormholes,
    /// gateways or other bypasses; the map replaces the links it draws.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bypasses: Option<Vec<BypassLink>>,
    /// The L-Gate as it now reads, present only when an op rewrote the global flags.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lgate: Option<LGate>,
    /// The global flags as they now read, present only when an op rewrote them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub global_flags: Option<Vec<Flag>>,
    /// Whether the Kaleidoscope is to come, present only when an op rewrote the global flags.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kaleidoscope: Option<bool>,
    /// The save's settings as they now read, present only when an op rewrote one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settings: Option<archive::GalaxySettings>,
    /// Countries re-projected by an op; the app replaces its copy of each.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub countries: Vec<CountryNode>,
    /// Countries the document no longer holds; the app drops each.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removed_countries: Vec<u32>,
}

/// One line of the change log.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HistoryEntry {
    /// Position in the order ops were applied, from 1.
    pub seq: usize,
    pub description: Message,
}

/// The edits known to be broken for the open document, and whether anyone has looked at the
/// installed Stellaris version yet.
#[derive(Debug, Clone, PartialEq, Default, Serialize, TS)]
#[ts(export)]
pub struct KnownProblems {
    /// Those of the edits the document's kind takes. The first that names an op is the one that
    /// answers for it.
    pub problems: Vec<KnownProblem>,
    /// The installed Stellaris version as 4.7, when it is newer than the newest one the edits
    /// were tested on; `None` too when either is unknown.
    pub unchecked_game: Option<String>,
}

/// An edit in the change log that is turned off now, with the problem that turns it off.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct TurnedOffEdit {
    pub entry: HistoryEntry,
    pub problem: KnownProblem,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HistoryView {
    /// Applied ops, oldest first.
    pub undo: Vec<HistoryEntry>,
    /// Undone ops, next to redo first.
    pub redo: Vec<HistoryEntry>,
}

/// What `apply_op`, `undo` and `redo` return: the change log line, the systems the
/// map must replace, and the session state that depends on the edit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EditResult {
    pub entry: HistoryEntry,
    pub delta: GalaxyDelta,
    pub issues: Vec<Issue>,
    pub history: HistoryView,
    pub dirty: bool,
    /// Systems whose planets, stations or fleets changed, so their details are stale.
    pub details_stale: Vec<u32>,
    /// The bodies of [`Self::details_stale`] stand as they were, so their pages and what
    /// they roll stay.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub keeps_bodies: bool,
    /// The entities the op rewrote, for the inspector's changed-row badges.
    pub touched_entities: Vec<EntityAddr>,
    /// Whether the classification of the systems the op touched, and the territory the
    /// scripts give them, may have moved with it.
    pub reclassifies: bool,
    /// The name the document is listed under, which renaming the player's empire changes.
    pub title: String,
    /// The save's `meta` as it now reads, which moving the date changes; `None` for a scenario.
    pub meta: Option<SaveMeta>,
    /// The known problem that warns of the edit just made; nothing for an undo or a redo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub warning: Option<KnownProblem>,
}
