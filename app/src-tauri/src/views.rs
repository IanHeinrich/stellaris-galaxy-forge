//! The shell's own IPC view types: what the updater, add and prepare commands answer with,
//! and what the document watcher reports.
//!
//! Each type derives `TS`; `cargo test -p sgf-app` writes the TypeScript
//! declarations to `app/src/generated/` (directory set in `.cargo/config.toml`).
//! The generated files are committed and never hand-edited.

use serde::{Deserialize, Serialize};
use sgf_core::export::ScenarioProfile;
use sgf_core::format::scenario::FeZone;
use sgf_core::ops::Created;
use sgf_core::prepare::RowSystems;
use sgf_core::projections::galaxy::SystemNode;
use sgf_core::session::{OpResult, Session};
use sgf_core::views::{EditResult, OpenResult};
use sgf_gamedata::empire_precursor::{EmpirePrecursor, PrecursorOffer, TakenPrecursor};
use sgf_gamedata::scripts::{ScenarioBypasses, ScenarioOwners};
use sgf_gamedata::special::SpecialSystem;
use ts_rs::TS;

/// What adding planets, megastructure rows or ambient objects answers with: the edit, and what
/// it created, in the order it wrote them, a planet before its moons.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Added {
    pub edit: EditResult,
    pub planets: Vec<u32>,
    pub megastructures: Vec<u32>,
    pub ambient_objects: Vec<u32>,
}

impl Added {
    /// What `result`, just applied to `session`, created.
    pub fn of(session: &Session, mut result: OpResult) -> Self {
        let Created {
            planets,
            megastructures,
            ambient_objects,
            ..
        } = std::mem::take(&mut result.created);
        Self {
            edit: session.edit_result(result),
            planets,
            megastructures,
            ambient_objects,
        }
    }
}

/// What adding a megastructure answers with: what it created, and the effects of its
/// construction left out, each as the type's script says it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AddedMegastructure {
    #[serde(flatten)]
    pub added: Added,
    /// Each effect the editor could not tell applies, or where.
    pub unsure: Vec<String>,
    /// Each effect that applies but that the editor does not write, such as a modifier the
    /// construction removes.
    pub unwritten: Vec<String>,
}

/// What a set of Prepare choices would do to the open scenario: the dialect it is written in,
/// the systems standing in each row, how many systems the choices change, and what the options
/// and a pair taken out do beside them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PreparePreview {
    pub profile: ScenarioProfile,
    /// Every row, in the panel's order, each row's systems in file order.
    pub rows: Vec<RowSystems>,
    pub changes: usize,
    /// The name of each op the edit is made of; empty when the choices change nothing.
    #[ts(type = "Array<import('./Op').Op['type']>")]
    pub ops: Vec<String>,
    /// The systems the game would roll near a seat that keeping the space around seats clear
    /// gives a plain system; empty with the option off. Sorted.
    pub kept_clear: Vec<u32>,
    /// The systems the edit would cut off from the rest of the map. Sorted.
    pub cut_off: Vec<u32>,
    /// The systems New random seats would seat, in seat order; empty unless chosen.
    pub new_seats: Vec<u32>,
    /// The fallen empire zones New random zones would fit; empty unless chosen.
    pub new_zones: Vec<NewZone>,
    /// The spacing New random seats drew the seats at, when the map had no room for them as
    /// far apart as a random galaxy spaces empires; absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub seat_floor: Option<f64>,
    /// The map as the edit would leave it; absent when the choices change nothing, or when
    /// it was not asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub map: Option<PreparedMap>,
}

/// The map as a set of Prepare choices would leave the open scenario: what the commands that
/// read the map would answer after Apply.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PreparedMap {
    /// The systems the edit rewrites, as they would project.
    pub systems: Vec<SystemNode>,
    /// Every special system, in the scenario's system order.
    pub special: Vec<SpecialSystem>,
    /// Who would own each system at galaxy generation; absent where the scenario's scripts
    /// own nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub owners: Option<ScenarioOwners>,
    /// The bypasses the scripts and Paint a Galaxy's flagged pairs would place.
    pub bypasses: ScenarioBypasses,
}

/// A fallen empire zone New random zones would fit: the system anchoring it, and the zone.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewZone {
    pub system: u32,
    pub zone: FeZone,
}

/// What preparing a scenario answers with: the edit, and how many systems it changed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PreparedEdit {
    pub edit: EditResult,
    pub changes: usize,
}

/// What the running copy can do about an update: replace itself, or send the user
/// to the releases page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum InstallKind {
    App,
    Manual,
}

/// The update the endpoint offers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UpdateView {
    pub version: String,
    /// Empty when the manifest carries none.
    pub notes: String,
    /// The manifest's `pub_date`, null when it has none.
    pub date: Option<String>,
    pub install: InstallKind,
}

/// The answer to a check: what is running, what is on offer, and where the releases are.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UpdateCheck {
    pub current: String,
    pub update: Option<UpdateView>,
    pub releases_url: String,
}

/// How far the download an install drives has got.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UpdateProgress {
    #[ts(type = "number")]
    pub downloaded: u64,
    #[ts(type = "number | null")]
    pub total: Option<u64>,
    pub done: bool,
}

/// What happened to the open document's file since it was opened or last saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum DocumentChange {
    /// Something else wrote it.
    Changed,
    /// Nothing is at its path any more.
    Gone,
}

/// The open document's file changed on disk: which file, how, and whether the document holds
/// edits a reload would drop.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DocumentChanged {
    pub path: String,
    pub change: DocumentChange,
    pub dirty: bool,
}

/// What `restore_backup` did.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Restored {
    /// False when the file already matched the backup, so nothing was written.
    pub written: bool,
    /// The open document read again, when the file restored is its own.
    pub opened: Option<OpenResult>,
}

/// What the save's human empires hold of the install's precursors, which precursors the
/// install's intros can give one, and which of those the galaxy has given to the one empire
/// it can have.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EmpirePrecursors {
    /// Each human empire, in the order the save lists its players; empty for a scenario.
    pub empires: Vec<EmpirePrecursor>,
    /// Every precursor the install defines, in definition order; empty without game data.
    pub offers: Vec<PrecursorOffer>,
    /// Each precursor kept to one empire that the galaxy has given, in definition order;
    /// empty without game data.
    pub taken: Vec<TakenPrecursor>,
}
