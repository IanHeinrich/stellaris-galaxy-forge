//! The loaded document: original bytes held once, `meta` and the edit an op made to it,
//! the index, and the patch overlay. `pieces` yields original gaps and slot contents in
//! offset order.
//!
//! A document is a `.sav` or a static galaxy scenario script; the kind is sniffed from
//! the bytes and everything that differs between the two lives behind `format::Format`.

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use crate::Span;
use crate::archive::{self, DiskStamp, Place, RawSave, Written};
use crate::backup::{self, BackupCause};
use crate::format;
use crate::format::save::added::Added;
use crate::format::save::loaded::Loaded;
use crate::format::save::planet_extras::PlanetExtras;
use crate::format::scenario::index::{self as scenario, Changes, ScenarioIndex};
use crate::keys;
use crate::message::Message;
use crate::overlay::{Anchor, Content, Overlay, OverlayError};
use crate::projections::galaxy::ProjectionError;
use crate::scan::{self, Index, ScanError, Value, key_name};
use crate::validate::links::Table;
use crate::validate::{Issue, Severity};
use crate::views::DocumentKind;

/// The first bytes of a zip archive, which is what a `.sav` is.
const ZIP_MAGIC: [u8; 4] = [b'P', b'K', 3, 4];

#[derive(Debug, thiserror::Error)]
pub enum Error {
    Archive(#[from] archive::Error),
    Scan(#[from] ScanError),
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    Scenario(#[from] scenario::Error),
    NoPath,
    ChangedOnDisk {
        path: PathBuf,
    },
    /// The edits left `findings`, one known to break the game among them, so nothing at
    /// `path` was replaced. Only a copy takes the document as it stands.
    LinksBroken {
        path: PathBuf,
        findings: Vec<Issue>,
    },
    /// The edits left `findings`, none known to break the game, and nobody agreed to them, so
    /// nothing at `path` was replaced.
    LinksDisagree {
        path: PathBuf,
        findings: Vec<Issue>,
    },
    /// A copy was asked for over the file the session has open.
    CopyOverOriginal {
        path: PathBuf,
    },
    /// A document was to be written under a backup's name.
    BackupName {
        path: PathBuf,
    },
    /// `backup` is not named and placed as a backup of the file at `path`.
    NotABackup {
        path: PathBuf,
        backup: PathBuf,
    },
    /// The file at `path` was to be kept from pruning, or let go, and is no backup.
    NoBackup {
        path: PathBuf,
    },
    /// A backup was to take the name `path`, which another one has.
    BackupNameTaken {
        path: PathBuf,
    },
    /// The backup at `path` was to be put back and is damaged, so nothing was written.
    BackupUnreadable {
        path: PathBuf,
        detail: Message,
    },
    /// Putting a backup back would lose the session's unsaved edits, and nobody agreed to it.
    UnsavedEdits,
}

impl Error {
    /// The refusal of a save to `path` its `findings` held back.
    pub(crate) fn held(path: &Path, findings: Vec<Issue>) -> Self {
        let path = path.to_path_buf();
        if findings.iter().any(|f| f.severity == Severity::Error) {
            Self::LinksBroken { path, findings }
        } else {
            Self::LinksDisagree { path, findings }
        }
    }

    /// The failure as the player reads it; `Display` is its English.
    pub fn message(&self) -> Message {
        match self {
            Self::Archive(e) => e.message(),
            Self::Scan(e) => Message::new("errors.document.scan").arg("error", e.message()),
            Self::Io { path, source } => Message::new("errors.archive.io")
                .arg("path", path.display().to_string())
                .arg("detail", source.to_string()),
            Self::Scenario(e) => e.message(),
            Self::NoPath => Message::new("errors.document.no_path"),
            Self::ChangedOnDisk { path } => Message::new("errors.document.changed_on_disk")
                .arg("path", path.display().to_string()),
            Self::LinksBroken { path, .. } => {
                Message::new("errors.document.links_broken").arg("path", path.display().to_string())
            }
            Self::LinksDisagree { path, .. } => Message::new("errors.document.links_disagree")
                .arg("path", path.display().to_string()),
            Self::CopyOverOriginal { path } => Message::new("errors.document.copy_over_original")
                .arg("path", path.display().to_string()),
            Self::BackupName { path } => {
                Message::new("errors.document.backup_name").arg("path", path.display().to_string())
            }
            Self::NotABackup { path, backup } => Message::new("errors.document.not_a_backup")
                .arg("path", path.display().to_string())
                .arg("backup", backup.display().to_string()),
            Self::NoBackup { path } => {
                Message::new("errors.document.no_backup").arg("path", path.display().to_string())
            }
            Self::BackupNameTaken { path } => {
                Message::new("errors.document.backup_name_taken").arg("name", backup::name_of(path))
            }
            Self::BackupUnreadable { path, detail } => {
                Message::new("errors.document.backup_unreadable")
                    .arg("backup", backup::name_of(path))
                    .arg("detail", detail)
            }
            Self::UnsavedEdits => Message::new("errors.app.unsaved_changes"),
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message().fmt(f)
    }
}

/// Where a save landed and the backup it displaced, if any.
#[derive(Clone, Debug, PartialEq)]
pub struct SaveOutcome {
    pub path: PathBuf,
    pub backup: Option<PathBuf>,
    /// `false` when the file at `path` already held these bytes, so it was left alone.
    pub written: bool,
    /// The links the edits left disagreeing, which the caller agreed to write.
    pub findings: Vec<Issue>,
    /// Why the file at `path` was written over.
    pub cause: BackupCause,
    /// What a session's save changed since the session was opened or last saved, in the order
    /// it was done; none for a write no session made.
    pub changes: Vec<Message>,
    /// The file as this write left it.
    pub(crate) stamp: Option<DiskStamp>,
}

impl SaveOutcome {
    /// What `written` did to `path`.
    pub(crate) fn of(path: &Path, cause: BackupCause, written: Written) -> Self {
        Self {
            path: path.to_path_buf(),
            backup: written.backup,
            written: written.written,
            findings: Vec::new(),
            cause,
            changes: Vec::new(),
            stamp: written.stamp,
        }
    }
}

/// What a save asks of its bytes as read back from disk, with their index, before they
/// replace anything: the findings that hold it back, none to let it through.
pub(crate) type Review<'r> = dyn FnOnce(&[u8], &Index) -> Vec<Issue> + 'r;

/// Whether inserted bytes open a `nebula=` statement, which is how a save tells the
/// sections an op added from anything else it inserted at the same offset.
fn opens_nebula(bytes: &[u8]) -> bool {
    bytes
        .trim_ascii_start()
        .strip_prefix(keys::NEBULA.as_bytes())
        .is_some_and(|rest| rest.trim_ascii_start().starts_with(b"="))
}

/// A save's `nebula` sections as the bytes now stand, in emission order.
fn save_nebulae(index: &Index, overlay: &Overlay, original: &[u8]) -> Vec<Anchor> {
    let mut anchors: Vec<Anchor> = index
        .sections_named(keys::NEBULA)
        .map(|s| Anchor::Original(s.stmt))
        .filter(|&a| !overlay.removed(a, original))
        .collect();
    anchors.extend(
        overlay
            .slots()
            .filter(|&(anchor, bytes)| anchor.is_inserted() && opens_nebula(bytes))
            .map(|(anchor, _)| anchor),
    );
    anchors.sort_unstable();
    anchors
}

/// Which format `path` holds, read from its first bytes; the extension is never trusted.
/// A file that cannot be read is treated as text, so opening it reports the read error.
pub fn sniff(path: impl AsRef<Path>) -> DocumentKind {
    let mut header = [0u8; 4];
    let read = File::open(path).and_then(|mut f| f.read_exact(&mut header));
    if read.is_ok() && header == ZIP_MAGIC {
        DocumentKind::Save
    } else {
        DocumentKind::Scenario
    }
}

/// Whether the file at `path` is a save, read as [`sniff`] does.
pub fn is_save_file(path: impl AsRef<Path>) -> bool {
    sniff(path) == DocumentKind::Save
}

/// Whether `bytes`, those of the file at `path`, are whole: a save's two members inflate and
/// pass their CRCs. A scenario has no checksum and may be half typed, so any text will do, and
/// anything else must read as one. `save` says the file must be a save whatever `bytes` open
/// with.
pub(crate) fn check_file_bytes(bytes: &[u8], path: &Path, save: bool) -> Result<(), Error> {
    if save || bytes.starts_with(&ZIP_MAGIC) {
        return Ok(archive::check_sav_bytes(bytes, path)?);
    }
    if bytes.is_empty() || std::str::from_utf8(bytes).is_err() {
        ScenarioIndex::build_indexed(bytes)?;
    }
    Ok(())
}

/// Whether `bytes`, which open with nothing a save does, are those of a damaged save: the file
/// at `path` or the one it is a backup of is named as a save, and nothing in them is a scenario.
fn was_a_save(bytes: &[u8], path: &Path) -> bool {
    let name = backup::name_of(path).to_ascii_lowercase();
    let named = name.ends_with(".sav") || name.contains(".sav.bak-");
    let block = keys::scenario::STATIC_GALAXY_SCENARIO.as_bytes();
    named && memchr::memmem::find(bytes, block).is_none()
}

/// What each kind keeps about its bytes beyond the index, read again by its format's
/// refresh after every edit, undo and redo.
#[derive(Clone, Debug)]
enum Body {
    Save {
        /// The top-level `nebula` statements in emission order, the ones an op inserted
        /// among them.
        nebulae: Vec<Anchor>,
        /// The systems, planets and deposits an op wrote.
        added: Box<Added>,
        /// See [`Self::anomaly_finders`] and [`Self::clearing_cost`].
        extras: Box<PlanetExtras>,
    },
    Scenario(Box<ScenarioIndex>),
}

/// The `added` a scenario answers with: it keeps its own id map.
static NOTHING_ADDED: Added = Added::new();

#[derive(Clone, Debug)]
pub struct Document {
    original: Arc<Vec<u8>>,
    meta: Vec<u8>,
    /// The `meta` bytes as an op rewrote them; `None` while they stand as loaded.
    edited_meta: Option<Vec<u8>>,
    index: Index,
    overlay: Overlay,
    body: Body,
    /// See [`Self::inner_index`]; one cell per section, so a damaged one is nobody
    /// else's business.
    inner: HashMap<&'static str, OnceLock<Option<Index>>>,
    /// Shared by the copies of the document, which were opened with the same bytes.
    loaded: Arc<Loaded>,
}

/// An empty cell for each block of rows that stands inside another section, which is what
/// [`Document::inner_index`] answers for.
fn inner_cells() -> HashMap<&'static str, OnceLock<Option<Index>>> {
    Table::all()
        .filter_map(Table::inner)
        .map(|(name, _)| (name, OnceLock::new()))
        .collect()
}

/// The statements inside a top-level block section, indexed as if they were a file, so
/// `planets.planet` and `starbase_mgr.starbases` expose their entities. `None` when the
/// section is absent.
pub(crate) fn scan_inner(
    index: &Index,
    src: &[u8],
    section: &'static str,
) -> Result<Option<Index>, ProjectionError> {
    let Some(outer) = index.section(section) else {
        return Ok(None);
    };
    let Value::Block { open, close } = outer.value else {
        return Err(ProjectionError::SectionField {
            section,
            reason: "expected a block".to_owned(),
        });
    };
    scan::scan_range(src, open + 1..close)
        .map(Some)
        .map_err(|e| ProjectionError::SectionField {
            section,
            reason: e.to_string(),
        })
}

impl Document {
    /// Read a document and index it, as the kind its bytes say it is.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, Error> {
        let path = path.as_ref();
        match sniff(path) {
            DocumentKind::Save => Self::from_save(archive::read_sav(path)?, path),
            DocumentKind::Scenario => {
                let text = std::fs::read(path).map_err(|source| Error::Io {
                    path: path.to_path_buf(),
                    source,
                })?;
                Self::from_text(text, path)
            }
        }
    }

    /// [`Self::load`] on the bytes of the file at `path`, already read.
    pub(crate) fn from_file_bytes(bytes: &[u8], path: &Path) -> Result<Self, Error> {
        if bytes.starts_with(&ZIP_MAGIC) {
            return Self::from_save(archive::read_sav_bytes(bytes, path)?, path);
        }
        Self::from_text(bytes.to_vec(), path)
    }

    /// The save at `path`, inflated. A member that cannot be indexed, or a gamestate that holds
    /// nothing, is no whole save's.
    fn from_save(raw: RawSave, path: &Path) -> Result<Self, Error> {
        scan::check(&raw.meta)
            .map_err(|e| archive::damaged(path, archive::Error::from(e).message()))?;
        let doc = Self::from_bytes(raw.gamestate, raw.meta)
            .map_err(|e| archive::damaged(path, e.message()))?;
        if doc.index.sections().is_empty() {
            return Err(archive::damaged(path, Message::new("errors.archive.empty")).into());
        }
        Ok(doc)
    }

    fn from_text(text: Vec<u8>, path: &Path) -> Result<Self, Error> {
        let was_a_save = was_a_save(&text, path);
        Self::from_scenario_bytes(text).map_err(|e| match was_a_save {
            true => archive::damaged(path, e.message()).into(),
            false => e,
        })
    }

    pub fn from_bytes(gamestate: Vec<u8>, meta: Vec<u8>) -> Result<Self, Error> {
        let index = scan::scan(&gamestate)?;
        let overlay = Overlay::new();
        let nebulae = save_nebulae(&index, &overlay, &gamestate);
        Ok(Self {
            original: Arc::new(gamestate),
            meta,
            edited_meta: None,
            index,
            overlay,
            body: Body::Save {
                nebulae,
                added: Box::new(Added::new()),
                extras: Box::default(),
            },
            inner: inner_cells(),
            loaded: Arc::default(),
        })
    }

    /// Index a static galaxy scenario script; a document of this kind carries no `meta`.
    pub fn from_scenario_bytes(text: Vec<u8>) -> Result<Self, Error> {
        let (scenario, index) = ScenarioIndex::build_indexed(&text)?;
        Ok(Self {
            original: Arc::new(text),
            meta: Vec::new(),
            edited_meta: None,
            index,
            overlay: Overlay::new(),
            body: Body::Scenario(Box::new(scenario)),
            inner: inner_cells(),
            loaded: Arc::default(),
        })
    }

    pub fn kind(&self) -> DocumentKind {
        match self.body {
            Body::Save { .. } => DocumentKind::Save,
            Body::Scenario(_) => DocumentKind::Scenario,
        }
    }

    /// The scenario's body index, `None` for a save.
    pub fn scenario(&self) -> Option<&ScenarioIndex> {
        match &self.body {
            Body::Scenario(scenario) => Some(scenario.as_ref()),
            Body::Save { .. } => None,
        }
    }

    /// The line, from 1, a scenario's `anchor` starts on in the text the document now holds;
    /// `None` for a save.
    pub(crate) fn scenario_line(&self, anchor: Anchor) -> Option<u32> {
        let scenario = self.scenario()?;
        let newlines = |bytes: &[u8]| memchr::memchr_iter(b'\n', bytes).count();
        let (mut added, mut removed) = (0, 0);
        for (slot, bytes) in self.overlay.slots().take_while(|(slot, _)| *slot < anchor) {
            added += newlines(bytes);
            removed += newlines(&self.original[slot.start()..slot.end()]);
        }
        let opened = scenario.line_at(anchor.start()) as usize;
        Some(crate::as_u32(opened + added - removed))
    }

    /// A save's `nebula` statements in emission order, one per top-level section the
    /// document now holds; empty for a scenario, which lists its own
    /// ([`ScenarioIndex::nebulae`]).
    pub fn nebulae(&self) -> &[Anchor] {
        match &self.body {
            Body::Save { nebulae, .. } => nebulae,
            Body::Scenario(_) => &[],
        }
    }

    /// A save's systems, planets and deposits an op wrote, which the index cannot know;
    /// none for a scenario.
    pub(crate) fn added(&self) -> &Added {
        match &self.body {
            Body::Save { added, .. } => added,
            Body::Scenario(_) => &NOTHING_ADDED,
        }
    }

    /// A save's added registry, to keep what its bytes cannot say; `None` for a scenario.
    pub(crate) fn added_mut(&mut self) -> Option<&mut Added> {
        match &mut self.body {
            Body::Save { added, .. } => Some(added),
            Body::Scenario(_) => None,
        }
    }

    /// Re-read the scenario statements `slots` hold from their current bytes, so the id
    /// map matches what the document now holds.
    pub(crate) fn refresh_scenario(&mut self, slots: &[Anchor]) -> Result<Changes, Error> {
        match &mut self.body {
            Body::Scenario(scenario) => {
                Ok(scenario.refresh(&self.original, &self.overlay, slots)?)
            }
            Body::Save { .. } => Ok(Changes::default()),
        }
    }

    /// Re-read which entities the save's `slots` now hold, so one an op wrote is found and
    /// one an undo took away is gone; with `nebulae`, also which statements are `nebula`
    /// sections, so one an op erased is gone and one it inserted is listed.
    pub(crate) fn refresh_save(&mut self, slots: &[Anchor], nebulae: bool) {
        let Body::Save {
            nebulae: listed,
            added,
            ..
        } = &mut self.body
        else {
            return;
        };
        added.refresh(&self.original, &self.index, &self.overlay, slots);
        if nebulae {
            *listed = save_nebulae(&self.index, &self.overlay, &self.original);
        }
    }

    /// The original bytes as loaded.
    pub fn original(&self) -> &[u8] {
        &self.original
    }

    /// The `meta` bytes as they now stand; empty for a scenario.
    pub fn meta(&self) -> &[u8] {
        self.edited_meta.as_deref().unwrap_or(&self.meta)
    }

    /// The `meta` bytes as loaded.
    pub fn original_meta(&self) -> &[u8] {
        &self.meta
    }

    /// The `meta` bytes an op rewrote; `None` while they stand as loaded.
    pub(crate) fn edited_meta(&self) -> Option<&[u8]> {
        self.edited_meta.as_deref()
    }

    /// Make `bytes` the `meta`; returns the edit it displaced, as [`Self::edited_meta`]
    /// held it.
    pub(crate) fn replace_meta(&mut self, bytes: Vec<u8>) -> Option<Vec<u8>> {
        let edited = (bytes != self.meta).then_some(bytes);
        self.restore_meta(edited)
    }

    /// Undo helper: put back an edit [`Self::replace_meta`] returned, `None` being the
    /// bytes as loaded; returns the edit it displaced.
    pub(crate) fn restore_meta(&mut self, edited: Option<Vec<u8>>) -> Option<Vec<u8>> {
        std::mem::replace(&mut self.edited_meta, edited)
    }

    pub fn index(&self) -> &Index {
        &self.index
    }

    /// The body of a section whose entities sit one level deeper than the index records
    /// (`planets.planet`), indexed as if it were a file; `None` when the document has no
    /// such section. `queue_mgr` and `item_mgr` stand inside `construction`. A section is
    /// scanned on the first call for it and kept, because no op rewrites one, and one that
    /// will not scan fails only its own callers.
    pub(crate) fn inner_index(&self, section: &str) -> Result<Option<&Index>, ProjectionError> {
        let Some((name, cell)) = self.inner.get_key_value(section) else {
            return Ok(None);
        };
        if let Some(scanned) = cell.get() {
            return Ok(scanned.as_ref());
        }
        let scan = |index| scan_inner(index, &self.original, name);
        let scanned = match *name {
            keys::QUEUE_MGR | keys::ITEM_MGR => {
                match scan_inner(&self.index, &self.original, keys::CONSTRUCTION)? {
                    Some(construction) => scan(&construction)?,
                    None => None,
                }
            }
            _ => scan(&self.index)?,
        };
        Ok(cell.get_or_init(|| scanned).as_ref())
    }

    /// The countries that have found the anomaly on planet `planet`: those whose
    /// `events.anomalies` lists it, in file order. Empty for a scenario.
    pub(crate) fn anomaly_finders(&self, planet: u32) -> Vec<u32> {
        match &self.body {
            Body::Save { extras, .. } => extras.anomaly_finders(self, planet),
            Body::Scenario(_) => Vec::new(),
        }
    }

    /// The countries whose `surveyed_deposit_holders` lists planet `planet`, in file order.
    /// Empty for a scenario.
    pub(crate) fn surveyors(&self, planet: u32) -> Vec<u32> {
        match &self.body {
            Body::Save { extras, .. } => extras.surveyors(self, planet),
            Body::Scenario(_) => Vec::new(),
        }
    }

    /// Whether a country other than `country` lists planet `planet` in its
    /// `surveyed_deposit_holders`. False for a scenario.
    pub(crate) fn surveyed_by_another(&self, country: u32, planet: u32) -> bool {
        match &self.body {
            Body::Save { extras, .. } => extras.surveyed_by_another(self, country, planet),
            Body::Scenario(_) => false,
        }
    }

    /// What clearing blocker `deposit` costs, while a construction item clears it. `None`
    /// for a scenario.
    pub(crate) fn clearing_cost(&self, deposit: u32) -> Option<&[(String, f64)]> {
        match &self.body {
            Body::Save { extras, .. } => extras.clearing_cost(self, deposit),
            Body::Scenario(_) => None,
        }
    }

    /// [`Self::inner_index`] of `section` where something has asked for it.
    pub(crate) fn scanned_inner(&self, section: &str) -> Option<&Index> {
        self.inner.get(section)?.get()?.as_ref()
    }

    pub(crate) fn loaded(&self) -> &Arc<Loaded> {
        &self.loaded
    }

    pub fn overlay(&self) -> &Overlay {
        &self.overlay
    }

    /// Whether any slot exists or `meta` was rewritten, i.e. saving would not reproduce
    /// the original.
    pub fn is_dirty(&self) -> bool {
        !self.overlay.is_empty() || self.edited_meta.is_some()
    }

    /// Bytes currently standing for `anchor`: its slot's content, or the original bytes
    /// when no slot touches it. See [`Overlay::current`].
    pub fn current(&self, anchor: impl Into<Anchor>) -> Result<&[u8], OverlayError> {
        self.overlay.current(anchor.into(), &self.original)
    }

    /// Replace the bytes standing for `anchor`; returns the previous replacement if the
    /// slot existed. See [`Overlay::replace`].
    pub fn replace(
        &mut self,
        anchor: impl Into<Anchor>,
        bytes: impl Into<Content>,
    ) -> Result<Option<Content>, OverlayError> {
        let anchor = anchor.into();
        self.in_bounds(anchor)?;
        self.forget(anchor);
        self.overlay.replace(anchor, bytes)
    }

    /// Insert `bytes` at original offset `at`. See [`Overlay::insert`].
    pub fn insert(&mut self, at: usize, bytes: impl Into<Content>) -> Result<Anchor, OverlayError> {
        self.in_bounds(Span::new(at, at).into())?;
        self.overlay.insert(at, bytes)
    }

    /// Undo helper: put back `prev` or remove the slot when `None`. See [`Overlay::restore`].
    pub fn restore(&mut self, anchor: impl Into<Anchor>, prev: Option<Content>) {
        let anchor = anchor.into();
        self.forget(anchor);
        self.overlay.restore(anchor, prev);
    }

    /// Drop what is kept of the bytes standing for `anchor`, which are about to change.
    fn forget(&mut self, anchor: Anchor) {
        if let Body::Save { extras, .. } = &mut self.body {
            extras.forget(anchor);
        }
    }

    /// The current bytes as a sequence of slices to stream to the writer: original gaps
    /// interleaved with slot contents. With no slots it yields the whole original once,
    /// so a no-edit save is byte-identical.
    pub fn pieces(&self) -> impl Iterator<Item = &[u8]> {
        self.overlay.pieces(&self.original)
    }

    /// Write the current document to `path`, backing up any existing file first. Refuses with
    /// [`Error::BackupName`] when `path` is named as a backup.
    pub fn save_as(&self, path: impl AsRef<Path>) -> Result<SaveOutcome, Error> {
        self.save_as_with(path, |_| {})
    }

    /// [`Self::save_as`], reporting write progress as a fraction in `0..=1`.
    pub fn save_as_with(
        &self,
        path: impl AsRef<Path>,
        progress: impl FnMut(f64),
    ) -> Result<SaveOutcome, Error> {
        self.save_reviewed(&Place::new(path.as_ref())?, None, progress)
    }

    /// [`Self::save_as_with`], held back by whatever `review` finds in the file it wrote.
    pub(crate) fn save_reviewed(
        &self,
        place: &Place<'_>,
        review: Option<Box<Review<'_>>>,
        mut progress: impl FnMut(f64),
    ) -> Result<SaveOutcome, Error> {
        backup::check_name(place.path())?;
        let written = format::of(self.kind()).save(self, place, review, &mut progress)?;
        let cause = BackupCause::SaveAs { from: None };
        Ok(SaveOutcome::of(place.path(), cause, written))
    }

    /// Bytes per top-level key (duplicates summed), largest first.
    pub fn section_sizes(&self) -> Vec<(String, usize)> {
        let mut sizes: HashMap<String, usize> = HashMap::new();
        for s in self.index.sections() {
            *sizes
                .entry(key_name(&self.original, s).into_owned())
                .or_default() += s.stmt.len();
        }
        let mut sizes: Vec<_> = sizes.into_iter().collect();
        sizes.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        sizes
    }

    /// The overlay does not hold the original, so the document bounds every anchor.
    fn in_bounds(&self, anchor: Anchor) -> Result<(), OverlayError> {
        let len = self.original.len();
        if anchor.end() > len {
            return Err(OverlayError::OutOfBounds {
                span: Span::new(anchor.start(), anchor.end()),
                len,
            });
        }
        Ok(())
    }
}
