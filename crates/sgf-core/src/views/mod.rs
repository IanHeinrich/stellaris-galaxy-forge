//! IPC view types: everything that crosses the Tauri boundary.
//!
//! Each type derives `TS`; `cargo test -p sgf-core` writes the TypeScript
//! declarations to `app/src/generated/` (directory set in `.cargo/config.toml`).
//! The generated files are committed and never hand-edited.
//!
//! The document itself never crosses IPC. The map receives one [`GalaxyView`]
//! on open and, later, [`GalaxyDelta`]s naming the systems an op re-projected.

mod body_spawn;
mod capabilities;
pub mod details;
pub mod diplomacy;
mod edit;
mod error;
pub mod government;
pub mod heaven;
pub mod leader_roster;
pub mod leaders;
mod planet_move;
pub mod relics;
mod search;
mod spawn;
pub mod species;
pub mod technologies;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::archive;
use crate::export::ExportReport;
use crate::message::Message;
use crate::projections::galaxy::{
    BypassLink, CountryNode, Galaxy, GalaxyGraph, HeaderField, LGate, Nebula, SystemNode, Wayline,
    Waystation,
};
use crate::validate::Issue;
pub use capabilities::{Capabilities, FlagLevels, MegastructureAdds};
pub use edit::{EditResult, GalaxyDelta, HistoryEntry, HistoryView, KnownProblems, TurnedOffEdit};
pub use error::{ErrorKind, SgfError};
pub use planet_move::{
    OrbitPlacement, PlanetMoveCheck, PlanetMoveTarget, PlanetMoveTargets, PlanetMoveWarning,
    PlanetMoveWarningKind, PlanetRefusal,
};
pub use search::{SearchHit, SearchKind, SearchResult};

/// The save list's types live with the directory scan that finds the files.
pub use crate::archive::SaveMeta;
pub use crate::backup::BackupRow;
pub use crate::library::SaveFile;

/// The whole galaxy as the map draws it. Sent once on open.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GalaxyView {
    /// In file order.
    pub systems: Vec<SystemNode>,
    pub nebulae: Vec<Nebula>,
    pub bypasses: Vec<BypassLink>,
    pub waystations: Vec<Waystation>,
    pub waylines: Vec<Wayline>,
    pub countries: Vec<CountryNode>,
    /// The country of the save's first player; absent for a scenario or a save with none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub player_country: Option<u32>,
    /// The country of every human player, the first player's first; empty for a scenario.
    pub player_countries: Vec<u32>,
    pub galaxy_radius: f64,
    pub core_radius: f64,
    /// Connected components over lanes at load.
    pub components: usize,
    /// A scenario's header keys in file order, duplicates kept; empty for a save.
    pub header: Vec<HeaderField>,
    /// What day-one's L-Cluster roll landed on; `None` when the galaxy has no L-Gate, or
    /// for a scenario.
    pub lgate: Option<LGate>,
    /// The setup-screen settings the save was started with; `None` for a scenario.
    pub settings: Option<archive::GalaxySettings>,
    /// Day one rolled for the Kaleidoscope to come; `false` for a scenario.
    pub kaleidoscope: bool,
    /// The save's global flags, in file order; empty for a scenario.
    pub global_flags: Vec<Flag>,
}

impl GalaxyView {
    /// The galaxy plus the countries a document that has them owns.
    pub fn new(
        galaxy: &Galaxy,
        countries: &[CountryNode],
        player_countries: &[u32],
        components: usize,
    ) -> Self {
        Self {
            systems: galaxy
                .order
                .iter()
                .filter_map(|id| galaxy.systems.get(id).cloned())
                .collect(),
            nebulae: galaxy.nebulae.clone(),
            bypasses: galaxy.bypasses.clone(),
            waystations: galaxy.waystations.clone(),
            waylines: galaxy.waylines.clone(),
            countries: countries.to_vec(),
            player_country: player_countries.first().copied(),
            player_countries: player_countries.to_vec(),
            galaxy_radius: galaxy.galaxy_radius,
            core_radius: galaxy.core_radius,
            components,
            header: galaxy.header.clone(),
            lgate: galaxy.lgate,
            settings: galaxy.settings.clone(),
            kaleidoscope: galaxy.kaleidoscope,
            global_flags: galaxy.global_flags.clone(),
        }
    }
}

impl From<&GalaxyGraph> for GalaxyView {
    fn from(g: &GalaxyGraph) -> Self {
        Self::new(g, &g.countries, &g.player_countries, g.baseline_components)
    }
}

/// A flag an entity's `flags` block holds, as scripts set and test it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Flag {
    /// The key, with the scope's id appended for a script's `name@scope`.
    pub name: String,
    pub value: FlagValue,
}

/// What a flag's key holds: the date it was set, in the hours the game counts, and for a
/// timed flag the days it lasts from then. A timed flag past its days stays in the save.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FlagValue {
    Plain {
        date: u32,
    },
    Timed {
        date: u32,
        days: i32,
    },
    /// A value that is neither a date nor a whole timer, kept as the file writes it.
    Other {
        text: String,
    },
}

/// The two file formats a session can hold: a `.sav` archive, or a static galaxy
/// scenario script (`map/setup_scenarios/*.txt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum DocumentKind {
    Save,
    Scenario,
}

impl DocumentKind {
    /// The refusal of its argument `op` for a document of this kind.
    pub(crate) fn unsupported(self) -> Message {
        Message::new(match self {
            Self::Save => "errors.op.unsupported.save",
            Self::Scenario => "errors.op.unsupported.scenario",
        })
    }
}

impl std::fmt::Display for DocumentKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Save => "save",
            Self::Scenario => "scenario",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OpenResult {
    /// `None` for a document that has never been saved.
    pub path: Option<String>,
    /// See [`SaveFile::cloud`].
    pub cloud: bool,
    pub kind: DocumentKind,
    /// The scenario carries Paint a Galaxy's scripts or flags, or Forge's header for
    /// that mod; false for a save.
    pub painted: bool,
    /// The document's own name: the empire's, or the scenario's `name`.
    pub title: String,
    /// The save header; `None` for a scenario.
    pub meta: Option<SaveMeta>,
    pub galaxy: GalaxyView,
    pub issues: Vec<Issue>,
    pub capabilities: Capabilities,
}

/// A lane as seen from one system, for the side panel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NeighbourView {
    pub id: u32,
    pub name_key: String,
    /// The saved travel-time length.
    pub length: f64,
    pub bridge: bool,
    /// Euclidean distance between the two systems now, for comparison with `length`;
    /// `None` when the endpoint does not exist or the place of either can't be read.
    pub distance: Option<f64>,
}

/// One system with its neighbours resolved, for the side panel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SystemDetail {
    pub system: SystemNode,
    /// In lane order.
    pub neighbours: Vec<NeighbourView>,
    pub nebula: Option<Nebula>,
}

impl SystemDetail {
    /// `None` when `id` is not a system.
    pub fn of(g: &GalaxyGraph, id: u32) -> Option<Self> {
        let system = g.systems.get(&id)?.clone();
        let neighbours = system
            .lanes
            .iter()
            .map(|lane| {
                let (name_key, distance) = match g.systems.get(&lane.to) {
                    Some(n) => (
                        n.name.stand_in(),
                        (n.knows_place() && system.knows_place())
                            .then(|| (n.x - system.x).hypot(n.y - system.y)),
                    ),
                    None => (String::new(), None),
                };
                NeighbourView {
                    id: lane.to,
                    name_key,
                    length: lane.length,
                    bridge: lane.bridge,
                    distance,
                }
            })
            .collect();
        let nebula = system.nebula.and_then(|i| g.nebulae.get(i).cloned());
        Some(Self {
            system,
            neighbours,
            nebula,
        })
    }
}

/// What clearing a save system for a ring world takes, as the game's frame clears it: every
/// body that is not a star and every belt.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RingWorldClearing {
    pub system: u32,
    /// Every body that goes, moons before the planets they orbit.
    pub bodies: Vec<u32>,
    /// How many of `bodies` orbit another of them.
    pub moons: u32,
    /// The bodies whose colonies go with them.
    pub colonies: Vec<u32>,
    pub belts: u32,
    /// The uncolonised bodies of `bodies` a starbase orbits, which stop the clearing: no save
    /// shows what the game does with a starbase whose body its frame removes.
    pub starbase_bodies: Vec<u32>,
    /// The `megastructures` rows that name a body of `bodies`, which go before it,
    /// since a body a row names is not deleted.
    pub megastructures: Vec<ClearedMegastructure>,
}

/// A megastructure row that clearing a system deletes with the body it names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ClearedMegastructure {
    pub id: u32,
    pub body: u32,
}

/// What a save empire knows of the galaxy or of some of its systems, beside how much there is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MapKnowledge {
    /// The systems its `visited_objects` lists.
    pub systems_visited: u32,
    pub systems: u32,
    /// The planets, moons and stars its `surveyed_deposit_holders` lists.
    pub bodies_surveyed: u32,
    /// The planets, moons and stars the systems hold.
    pub bodies: u32,
    /// Those it hasn't surveyed whose anomaly no country has found, which surveying them leaves
    /// unfound.
    pub anomalies_waiting: u32,
}

/// What `save` and `save_as` answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum SaveReply {
    Saved(SaveResult),
    /// Nothing was written: the edits left `findings`, one known to break the game among them.
    /// Only `save_copy` writes the document as it stands.
    LinksBroken {
        findings: Vec<Issue>,
    },
    /// Nothing was written: the edits left `findings`, none known to break the game. Saving
    /// again with `accept_mismatches` writes them.
    LinksDisagree {
        findings: Vec<Issue>,
    },
}

/// Where a save landed and the session state after.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SaveResult {
    pub path: String,
    /// See [`SaveFile::cloud`].
    pub cloud: bool,
    pub backup_path: Option<String>,
    pub dirty: bool,
}

/// What `export_scenario` returns: where the scenario landed, and what the export could
/// not carry over from the save.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ExportResult {
    pub save: SaveResult,
    pub report: ExportReport,
}

/// Payload of the `sgf://progress` event emitted while a save opens or writes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Progress {
    pub phase: ProgressPhase,
    /// 0..=1 within the whole operation.
    pub fraction: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum ProgressPhase {
    Read,
    Project,
    Validate,
    Write,
    Discover,
    Definitions,
    Localisation,
    Done,
}
