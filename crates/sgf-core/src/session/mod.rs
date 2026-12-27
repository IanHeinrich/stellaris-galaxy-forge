//! The one object the CLI and the app hold: document + projection + history.
//!
//! Every edit goes through [`Session::apply`], which runs the op, records it for
//! undo and validates the projection. Undo and redo replay recorded bytes.
//!
//! The details projection is built on first use. An op that stales it (`Op::reach`) has
//! what it staled read again in place when it can, and otherwise the projection is built
//! again. A scenario has no details sections at all: its systems' planets and resources come
//! from the initializer, which the app resolves through game data.

mod details;
mod edit;
mod file;
mod game_data;
mod journal;
mod query;
mod report;
mod save;
mod surveys;
mod trial;

use std::cell::OnceCell;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::backup;
use crate::document::{self, Document};
use crate::entity::EntityAddr;
use crate::format::save::details::DetailsProjection;
use crate::format::save::ring_world::RingWorldTypes;
use crate::format::{self, Format};
use crate::message::Message;
pub use crate::ops::Created;
use crate::ops::history::History;
use crate::ops::switches::{KnownProblem, OpSwitches, Versions};
use crate::ops::{OpError, Subject, SystemRadii};
use crate::projections::galaxy::{
    BypassLink, GalaxyGraph, ProjectionError, StarClasses, SystemNode, Wayline, Waystation,
};
pub use crate::validate::unread::Looked;
use crate::validate::unread::found;
use crate::validate::{self, Issue, validate};
use crate::views::{DocumentKind, ErrorKind, HistoryEntry, HistoryView, SgfError};
use file::DiskStamp;
pub use file::{DiskChange, SaveConsent};
use journal::Journal;
pub use save::{MegastructureStanding, SaveQueries};
pub use trial::Trial;

#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    Document(#[from] document::Error),
    Projection(#[from] ProjectionError),
}

impl SessionError {
    /// The failure as the player reads it; `Display` is its English.
    pub fn message(&self) -> Message {
        match self {
            Self::Document(e) => e.message(),
            Self::Projection(e) => e.message(),
        }
    }
}

impl std::fmt::Display for SessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message().fmt(f)
    }
}

impl From<SessionError> for SgfError {
    fn from(e: SessionError) -> Self {
        match e {
            SessionError::Document(e) => e.into(),
            SessionError::Projection(_) => Self::new(ErrorKind::Format, e.message()),
        }
    }
}

/// What an apply, undo or redo did, with the validator's verdict afterwards.
#[derive(Debug, Clone, PartialEq)]
pub struct OpResult {
    pub entry: HistoryEntry,
    /// The entities the op rewrote, sorted and deduplicated.
    pub subjects: Vec<Subject>,
    /// The systems among [`Self::subjects`], ascending.
    pub touched: Vec<u32>,
    /// The rows of a save the op added, rewrote or emptied, in file order, each by the id it had
    /// while it stood.
    pub rows: Vec<EntityAddr>,
    /// The systems whose details the op left stale, ascending.
    pub details_stale: Vec<u32>,
    /// Their bodies stand as they were: see [`crate::ops::DetailsReach::Placements`].
    pub keeps_bodies: bool,
    /// See [`crate::ops::OpReach::reclassifies`].
    pub reclassifies: bool,
    /// The whole waystation list when the op changed it, `None` when it stands as before.
    pub waystations: Option<Vec<Waystation>>,
    /// The whole wayline list when the op changed it, `None` when it stands as before.
    pub waylines: Option<Vec<Wayline>>,
    /// The whole bypass link list when the op changed it, `None` when it stands as before.
    pub bypasses: Option<Vec<BypassLink>>,
    /// See [`crate::ops::Applied::renumbered`]; an undo reports the renumbering that takes it
    /// back.
    pub renumbered: Vec<(u32, Option<u32>)>,
    /// What an apply or a redo added; nothing for an undo.
    pub created: Created,
    pub issues: Vec<Issue>,
    /// The known problem that warns of the op an apply took; nothing for an undo or a redo.
    pub warning: Option<KnownProblem>,
}

/// Where a session's document came from.
#[derive(Debug, Clone)]
enum Origin {
    /// The file it was opened from or last saved to.
    File(PathBuf),
    /// Nowhere: it is a new document, never saved.
    New,
    /// The backup at this path, which is only read.
    Backup(PathBuf),
}

#[derive(Debug, Clone)]
pub struct Session {
    origin: Origin,
    /// How the session's own file stood when it was opened or last saved, so a save in place can
    /// tell that something else wrote it since.
    stamp: Option<DiskStamp>,
    pub(crate) doc: Document,
    pub(crate) graph: GalaxyGraph,
    details: OnceCell<Arc<DetailsProjection>>,
    history: History,
    /// What the next save changes in the file as opened or last saved.
    journal: Journal,
    /// The links that disagreed in the file as opened, read when first asked for; `None` inside
    /// when they could not be read.
    opened_links: OnceCell<Option<Vec<Issue>>>,
    /// The disagreeing links the player agreed to save, which no later save asks about.
    agreed_links: Vec<Issue>,
    /// How the geometry ops size a system; the vanilla values until the shell sets the
    /// install's.
    radii: SystemRadii,
    /// What the loaded install says of stars; what is known without one until the shell
    /// sets the install's.
    stars: Arc<StarClasses>,
    /// Which megastructure types the loaded install makes ring worlds of; empty, and read by
    /// their keys, until the shell sets the install's.
    ring_world_types: Arc<RingWorldTypes>,
    /// The edits known to be broken; none until the shell sets them.
    switches: Arc<OpSwitches>,
    /// What `switches` is matched against.
    versions: Versions,
}

impl Session {
    /// Where the document was opened from or last saved to; `None` for one never saved, a copy
    /// of a backup among them.
    pub fn path(&self) -> Option<&Path> {
        match &self.origin {
            Origin::File(path) => Some(path),
            Origin::New | Origin::Backup(_) => None,
        }
    }

    /// The name of the file the document was read from or last saved to, a backup's for a copy
    /// of one; `None` for a new document.
    pub(crate) fn file_name(&self) -> Option<String> {
        match &self.origin {
            Origin::File(path) | Origin::Backup(path) => Some(backup::name_of(path)),
            Origin::New => None,
        }
    }

    /// The document: its bytes, edits and meta.
    pub fn doc(&self) -> &Document {
        &self.doc
    }

    /// The galaxy as the ops and the map read it.
    pub fn graph(&self) -> &GalaxyGraph {
        &self.graph
    }

    /// What the document kind holds, so the app shows only what it can answer for.
    pub fn kind(&self) -> DocumentKind {
        self.doc.kind()
    }

    /// The document's own name: the empire's, or the scenario's `name`.
    pub fn title(&self) -> String {
        self.format().title(&self.doc)
    }

    /// The ids `n` systems added to the document one after another take, by its format's
    /// rule: those `AddSystemFromSpec`, or `AddSystem` with no id, gives each in turn.
    pub fn next_system_ids(&self, n: usize) -> Result<Vec<u32>, OpError> {
        self.format().next_systems(&self.doc, &self.graph, n)
    }

    pub(crate) fn format(&self) -> &'static dyn Format {
        format::of(self.doc.kind())
    }

    /// The projection's issues and the document's own, as open and every edit report them.
    /// Once the details are built, their cached overlap findings are appended too: a plain
    /// open validates before anything has read the details, so it never shows one.
    pub fn validate(&self) -> Vec<Issue> {
        let mut issues = self.shown_issues();
        let looked = Looked::so_far(&self.doc);
        issues.extend(found(&self.doc, &self.graph, &issues, &looked));
        validate::sort(&mut issues);
        issues
    }

    /// The issues of the galaxy and of the details as far as they are built.
    fn shown_issues(&self) -> Vec<Issue> {
        let mut issues = validate_document(&self.doc, &self.graph);
        if let Some(details) = self.details.get() {
            issues.extend(details.issues(&self.doc, &self.graph));
        }
        issues
    }

    /// Each entry of the save that can't be read, a line each in English for the log: where it
    /// stands in the file and why it can't be read. The details add theirs once they are built, and
    /// an edit what it came upon.
    pub fn damaged(&self) -> Vec<String> {
        self.validate().iter().filter_map(Issue::detail).collect()
    }

    /// How much of the save has been looked through, for [`Self::damaged_since`].
    pub fn looked(&self) -> Looked {
        Looked::so_far(&self.doc)
    }

    /// Those of [`Self::damaged`] that this session or a copy of it came upon since `then`, and
    /// that no issue named before.
    pub fn damaged_since(&self, then: &Looked) -> Vec<String> {
        let looked = self.looked();
        if looked == *then {
            return Vec::new();
        }
        let mut listed = self.shown_issues();
        listed.extend(found(&self.doc, &self.graph, &listed, then));
        let news = found(&self.doc, &self.graph, &listed, &looked);
        news.iter().filter_map(Issue::detail).collect()
    }

    pub fn history(&self) -> HistoryView {
        self.history.entries()
    }

    pub fn system(&self, id: u32) -> Option<&SystemNode> {
        self.graph.systems.get(&id)
    }

    /// Whether the document differs from what was last opened or saved. A new one always does,
    /// and a copy of a backup once it is edited.
    pub fn is_dirty(&self) -> bool {
        matches!(self.origin, Origin::New) || !self.journal.is_clean(&self.history)
    }
}

fn validate_document(doc: &Document, graph: &GalaxyGraph) -> Vec<Issue> {
    let mut issues = validate(graph);
    issues.extend(format::of(doc.kind()).issues(doc, graph));
    validate::sort(&mut issues);
    issues
}
