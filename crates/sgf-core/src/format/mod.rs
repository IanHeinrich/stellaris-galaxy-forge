//! The one dispatch point between the document kinds.
//!
//! Everything a `.sav` and a scenario script do differently (projecting the galaxy,
//! finding the statement an entity lives in, re-reading it after an edit, planning an op
//! and writing the file back) is a method of [`Format`], or lives under `save/` and
//! `scenario/` where only that format's own code reaches it. The rest of the crate asks
//! the format, not the kind.

pub mod save;
pub mod scenario;

use std::path::{Path, PathBuf};

use crate::archive;
use crate::cst::{CstError, Node};
use crate::document::{self, Document, Review};
use crate::message::Message;
use crate::ops::{DetailsReach, Op, OpError, Plan, Planned, Subject};
use crate::overlay::Anchor;
use crate::projections::galaxy::{GalaxyGraph, ProjectionError};
use crate::scan::Index;
use crate::session::Session;
use crate::validate::Issue;
use crate::views::{Capabilities, DocumentKind, SaveMeta};

pub(crate) trait Format: Sync {
    /// Project the galaxy the map draws from the document as loaded.
    fn build_graph(&self, doc: &Document) -> Result<GalaxyGraph, ProjectionError>;

    /// Parse one statement's bytes the way this format's text reads.
    fn parse(&self, bytes: &[u8], base: usize) -> Result<Node, CstError>;

    /// The statement holding the subject's bytes.
    fn statement(&self, doc: &Document, subject: Subject) -> Result<Anchor, OpError>;

    /// Re-extract each touched entity from its current bytes; `slots` are the overlay
    /// slots the edit wrote. Returns the systems a nebula edit reassigned, which the op
    /// owes the map alongside what it rewrote.
    fn refresh(
        &self,
        doc: &mut Document,
        graph: &mut GalaxyGraph,
        touched: &[Subject],
        slots: &[Anchor],
    ) -> Result<Vec<Subject>, OpError>;

    /// Plan `op`: the edits it makes, its description and its inverse, or
    /// [`OpError::Unsupported`] before anything is planned when this format does not take
    /// it.
    fn write(&self, plan: &mut Plan, session: &Session, op: &Op) -> Result<Planned, OpError>;

    /// Plan together as many of the members a batch goes on with, `ops`, as this format writes
    /// faster at once than one after another, to the same bytes; how many it planned, with the
    /// one description and inverse of them all. `None` leaves the first to [`Self::write`].
    fn write_run(
        &self,
        _plan: &mut Plan,
        _session: &Session,
        _ops: &[Op],
    ) -> Result<Option<(usize, Planned)>, OpError> {
        Ok(None)
    }

    /// Plan the second step of an op that needs what its first step committed: the slots
    /// it freed, or the system it added standing in the graph to join a nebula. `None`
    /// for an op of one step.
    fn follow_up(
        &self,
        _plan: &mut Plan,
        _session: &Session,
        _op: &Op,
    ) -> Result<Option<Planned>, OpError> {
        Ok(None)
    }

    /// Write the document's current bytes to `path`, returning the backup it displaced; making
    /// room for that one leaves the backup at `spare`. What
    /// `review` finds in the file read back holds it from replacing anything; a format without
    /// [`Self::references`] asks it nothing.
    fn save(
        &self,
        doc: &Document,
        path: &Path,
        spare: Option<&Path>,
        review: Option<Box<Review<'_>>>,
        progress: &mut dyn FnMut(f64),
    ) -> Result<Option<PathBuf>, document::Error>;

    /// What the document calls itself: the empire name, or the scenario's `name`.
    fn title(&self, doc: &Document) -> String;

    /// The save header the document has; `None` for one without.
    fn meta(&self, doc: &Document) -> Result<Option<SaveMeta>, archive::Error>;

    /// Whether the document carries Paint a Galaxy's scripts or flags, or Forge's header for
    /// that mod.
    fn painted(&self, doc: &Document) -> bool;

    /// Issues of this format's own rules, beyond those every galaxy is checked by: from the
    /// document, and from `graph`, its galaxy.
    fn issues(&self, doc: &Document, graph: &GalaxyGraph) -> Vec<Issue>;

    /// The cross-references in `bytes`, indexed as `index`, that no longer hold. `None` for a
    /// format with no such rules, or bytes in a shape its rules cannot read.
    fn references(&self, _bytes: &[u8], _index: &Index) -> Option<Vec<Issue>> {
        None
    }

    /// What of the document as opened is in a shape the editor doesn't know, in English for the
    /// log. `links` is what [`Self::references`] found in it. Nothing for a format that doesn't
    /// tell.
    fn unfamiliar(&self, _doc: &Document, _links: Option<&[Issue]>) -> Vec<String> {
        Vec::new()
    }

    /// Whether the document holds the planets, stations and fleets the details
    /// projection is built from.
    fn has_details(&self, doc: &Document) -> bool {
        self.capabilities(doc).details
    }

    /// Whether an entity of this format is described by the inspector's curated rows.
    fn curates_entities(&self) -> bool;

    /// The systems whose details an op of reach `reach` leaves stale, `subjects` being what
    /// it rewrote, ascending.
    fn stale_details(&self, reach: DetailsReach, subjects: &[Subject]) -> Vec<u32>;

    /// Whether the systems an op of reach `reach` stales keep their bodies as they were, so
    /// what the app holds of each body stays.
    fn keeps_bodies(&self, _reach: DetailsReach) -> bool {
        false
    }

    /// Whether the queries only a save answers read this document; the refusal names
    /// `query`, the key of what the caller asked for, and why not.
    fn save_queries(&self, doc: &Document, query: &'static str) -> Result<(), OpError> {
        Err(OpError::Unsupported {
            op: Message::new(query),
            kind: doc.kind(),
        })
    }

    /// The layers, tabs and ops the app may offer for this document.
    fn capabilities(&self, doc: &Document) -> Capabilities;

    /// The ids `n` systems added to the document one after another take, by the format's own
    /// rule; `graph` is the document's galaxy.
    fn next_systems(
        &self,
        doc: &Document,
        graph: &GalaxyGraph,
        n: usize,
    ) -> Result<Vec<u32>, OpError>;
}

pub(crate) fn of(kind: DocumentKind) -> &'static dyn Format {
    match kind {
        DocumentKind::Save => &save::Save,
        DocumentKind::Scenario => &scenario::Scenario,
    }
}

/// The systems among `subjects` and those whose planets they name, ascending; with
/// `bodies_only`, only the latter.
pub(crate) fn stale_systems(subjects: &[Subject], bodies_only: bool) -> Vec<u32> {
    let mut ids: Vec<u32> = subjects
        .iter()
        .filter_map(|s| match *s {
            Subject::System(id) if !bodies_only => Some(id),
            Subject::Planet { system: id, .. } => Some(id),
            _ => None,
        })
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}
