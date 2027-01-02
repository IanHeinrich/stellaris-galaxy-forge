use std::cell::OnceCell;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::journal::Journal;
use super::{Origin, Session, SessionError};
use crate::archive;
pub(super) use crate::archive::DiskStamp;
use crate::archive::Place;
use crate::backup::{self, BackupCause, BackupFile};
use crate::document::{self, Document, Review, SaveOutcome};
use crate::format;
use crate::ops::SystemRadii;
use crate::ops::history::History;
use crate::ops::switches::Versions;
use crate::scan::Index;
use crate::validate::{self, Issue, Severity};

impl Session {
    /// Load a save or a scenario script and project its galaxy.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, SessionError> {
        let path = path.as_ref().to_path_buf();
        // Read before the bytes are, so a write that lands while they load still shows.
        let stamp = stamp(&path);
        let doc = Document::load(&path)?;
        archive::clear_left_behind(&path);
        let mut session = Self::from_document(Some(path), doc)?;
        session.stamp = stamp;
        Ok(session)
    }

    /// Hold `doc` as the session and project its galaxy. With no `path` the document has
    /// never been saved: it is dirty until a save-as names its file. Nothing records how
    /// the file at `path` stood, so the first save in place is not checked against it.
    pub fn from_document(path: Option<PathBuf>, doc: Document) -> Result<Self, SessionError> {
        Self::hold(path.map_or(Origin::New, Origin::File), doc)
    }

    fn hold(origin: Origin, doc: Document) -> Result<Self, SessionError> {
        let graph = format::of(doc.kind()).build_graph(&doc)?;
        Ok(Self {
            origin,
            stamp: None,
            doc,
            graph,
            details: OnceCell::new(),
            history: History::new(),
            journal: Journal::default(),
            opened_links: OnceCell::new(),
            agreed_links: Vec::new(),
            radii: SystemRadii::VANILLA,
            stars: Arc::default(),
            ring_world_types: Arc::default(),
            switches: Arc::default(),
            versions: Versions::default(),
        })
    }

    /// Open `backup`, one of the backups of the file at `path`, there or not, as a document with
    /// no file of its own. It is clean until it is edited, and saved only by a save-as.
    ///
    /// Refuses as [`Self::restore`] does what is no backup of that file or cannot be read.
    pub fn open_copy(
        path: impl AsRef<Path>,
        backup: impl AsRef<Path>,
    ) -> Result<Self, document::Error> {
        let backup = BackupFile::read(path.as_ref(), backup.as_ref())?;
        archive::clear_left_behind(path.as_ref());
        Self::from_backup(&backup, Origin::Backup(backup.path.clone()))
    }

    /// The backup this is a copy of, as it is named now, which writing the copy leaves in place.
    fn copied_backup(&self) -> Option<PathBuf> {
        match &self.origin {
            Origin::Backup(path) => Some(backup::standing(path)),
            Origin::File(_) | Origin::New => None,
        }
    }

    fn from_backup(backup: &BackupFile, origin: Origin) -> Result<Self, document::Error> {
        let doc = Document::from_file_bytes(&backup.bytes, &backup.path)
            .map_err(|e| backup.unreadable(e.message()))?;
        Self::hold(origin, doc).map_err(|e| backup.unreadable(e.message()))
    }

    /// Write to `path` (backing up any file there), which becomes the session's path.
    /// Refuses with [`document::Error::ChangedOnDisk`] when `path` is the session's own file
    /// and something else wrote it since it was opened or last saved, or since that was last
    /// looked at whatever was agreed to, and with
    /// [`document::Error::LinksBroken`] or [`document::Error::LinksDisagree`] when the edits
    /// left a cross-reference of the save that no longer holds.
    pub fn save_as(&mut self, path: impl AsRef<Path>) -> Result<SaveOutcome, document::Error> {
        self.save_as_with(path, SaveConsent::default(), |_| {})
    }

    /// [`Self::save_as`], reporting write progress as a fraction in `0..=1`. `consent` says
    /// which refusals the caller has agreed to go past; nothing goes past
    /// [`document::Error::LinksBroken`].
    pub fn save_as_with(
        &mut self,
        path: impl AsRef<Path>,
        consent: SaveConsent,
        progress: impl FnMut(f64),
    ) -> Result<SaveOutcome, document::Error> {
        self.write(path.as_ref(), None, consent, progress)
    }

    /// Write to `path`, whose backups make room for the new one without the one this is a copy
    /// of or the one at `wanted`.
    fn write(
        &mut self,
        path: &Path,
        wanted: Option<&Path>,
        consent: SaveConsent,
        progress: impl FnMut(f64),
    ) -> Result<SaveOutcome, document::Error> {
        // Another file is never checked for a change on disk: the file dialog already asked
        // about it. The session's own file is no conflict once it is gone.
        let own = self.path().is_some_and(|own| same_file(own, path));
        // What this one look finds is what the write goes by.
        let stood = DiskStamp::read(path)
            .map_err(|e| self.edits_open(archive::not_saved(path, e).into()))?;
        let cause = if own {
            match self.against(stood) {
                DiskChange::Changed => BackupCause::Overwrite,
                DiskChange::Unchanged | DiskChange::Gone => BackupCause::Edits,
            }
        } else {
            BackupCause::SaveAs {
                from: self.file_name(),
            }
        };
        if !consent.force && cause == BackupCause::Overwrite {
            return Err(document::Error::ChangedOnDisk {
                path: path.to_path_buf(),
            });
        }
        let mut agreed = Vec::new();
        let review = |bytes: &[u8], index: &Index| {
            let introduced = self.introduced_links(bytes, index);
            let broken = introduced.iter().any(|i| i.severity == Severity::Error);
            if broken || !consent.mismatches {
                return introduced;
            }
            agreed = introduced;
            Vec::new()
        };
        // Bytes nobody edited hold only what they were opened with.
        let review = self
            .doc
            .is_dirty()
            .then(|| Box::new(review) as Box<Review<'_>>);
        let spare = [self.copied_backup(), wanted.map(backup::standing)];
        let spare: Vec<&Path> = spare.iter().flatten().map(PathBuf::as_path).collect();
        let place = Place::over(path, stood).sparing(&spare);
        let mut outcome =
            self.doc
                .save_reviewed(&place, review, progress)
                .map_err(|e| match e {
                    // Only for its own file is the caller asked to write over the change.
                    document::Error::Archive(archive::Error::ChangedOnDisk { path, .. }) if own => {
                        document::Error::ChangedOnDisk { path }
                    }
                    e => self.edits_open(e),
                })?;
        self.agreed_links.extend(agreed.iter().cloned());
        outcome.findings = agreed;
        outcome.cause = cause;
        outcome.changes = self.journal.changes(&self.history);
        self.stamp = outcome.stamp;
        self.origin = Origin::File(outcome.path.clone());
        self.journal = Journal::matched_at(self.history.undo_len());
        Ok(outcome)
    }

    /// Write to `path`, or in place when it is `None`; either way the file already
    /// there is backed up first. Refuses as [`Self::save_as`] does.
    pub fn save_to(&mut self, path: Option<&Path>) -> Result<SaveOutcome, document::Error> {
        self.save_to_with(path, SaveConsent::default(), |_| {})
    }

    /// [`Self::save_to`], reporting write progress as a fraction in `0..=1`; `consent` as
    /// [`Self::save_as_with`] takes it.
    pub fn save_to_with(
        &mut self,
        path: Option<&Path>,
        consent: SaveConsent,
        progress: impl FnMut(f64),
    ) -> Result<SaveOutcome, document::Error> {
        self.save_sparing(path, None, consent, progress)
    }

    /// [`Self::save_to_with`], making room for the new backup without the one at `wanted`, which
    /// is about to be opened.
    pub fn save_sparing(
        &mut self,
        path: Option<&Path>,
        wanted: Option<&Path>,
        consent: SaveConsent,
        progress: impl FnMut(f64),
    ) -> Result<SaveOutcome, document::Error> {
        let path = path
            .or(self.path())
            .ok_or(document::Error::NoPath)?
            .to_path_buf();
        self.write(&path, wanted, consent, progress)
    }

    /// Write a copy to `path`, whatever is wrong with it, reporting write progress as a
    /// fraction in `0..=1`. The session keeps its own file and its unsaved edits. Refuses
    /// with [`document::Error::CopyOverOriginal`] when `path` is that file.
    pub fn save_copy_with(
        &self,
        path: impl AsRef<Path>,
        progress: impl FnMut(f64),
    ) -> Result<SaveOutcome, document::Error> {
        let path = path.as_ref();
        if self.path().is_some_and(|own| same_file(own, path)) {
            return Err(document::Error::CopyOverOriginal {
                path: path.to_path_buf(),
            });
        }
        let spare = self.copied_backup();
        let spare = spare.as_deref();
        let mut outcome = Place::new(path)
            .map_err(document::Error::from)
            .and_then(|place| {
                let place = place.sparing(spare.as_slice());
                self.doc.save_reviewed(&place, None, progress)
            })
            .map_err(|e| self.edits_open(e))?;
        outcome.cause = BackupCause::SaveAs {
            from: self.file_name(),
        };
        outcome.changes = self.journal.changes(&self.history);
        Ok(outcome)
    }

    /// [`backup::restore`] for a file other than the session's own, which leaves the backup this
    /// is a copy of in place too.
    pub fn restore_other(
        &self,
        path: &Path,
        backup: &Path,
        progress: impl FnMut(f64),
    ) -> Result<SaveOutcome, document::Error> {
        backup::restore_sparing(path, backup, self.copied_backup().as_deref(), progress)
    }

    /// Put `backup`, one of the backups of the session's own file, back in its place as
    /// [`backup::restore`] does, and read the session again from it: the document, its galaxy
    /// and no undo history. What the shell set, the edits turned off among it, stays.
    ///
    /// Refuses with [`document::Error::UnsavedEdits`] over unsaved edits unless `discard`, and
    /// with [`document::Error::BackupUnreadable`] when the session could not open the backup,
    /// both before anything is written. On an error the session stands as it did.
    pub fn restore(
        &mut self,
        backup: impl AsRef<Path>,
        discard: bool,
        mut progress: impl FnMut(f64),
    ) -> Result<SaveOutcome, document::Error> {
        let path = self.path().ok_or(document::Error::NoPath)?.to_path_buf();
        if !discard && self.is_dirty() {
            return Err(document::Error::UnsavedEdits);
        }
        let backup = BackupFile::read(&path, backup.as_ref())?;
        let mut restored = Self::from_backup(&backup, Origin::File(path.clone()))?;
        restored.take_shell_state(self);
        progress(backup::READ_SHARE);
        let outcome = backup.put_back(&path, None, progress)?;
        restored.stamp = outcome.stamp;
        *self = restored;
        Ok(outcome)
    }

    /// The links in `bytes`, this document as written and indexed as `index`, that disagree
    /// and did not in the file as opened, less the ones already agreed to and the ones
    /// the ops leave to the game. None when either cannot be read, so a save in a shape the rules
    /// do not know is written like any other.
    fn introduced_links(&self, bytes: &[u8], index: &Index) -> Vec<Issue> {
        let format = self.format();
        let mut written = format.references(bytes, index).unwrap_or_default();
        written.retain(|issue| issue.severity != Severity::Info);
        if written.is_empty() {
            return written;
        }
        let Some(opened) = self.opened_links() else {
            return Vec::new();
        };
        validate::added(&self.agreed_links, validate::added(opened, written))
    }

    /// The links that disagree in the file as opened; `None` when they cannot be read.
    fn opened_links(&self) -> Option<&[Issue]> {
        self.opened_links
            .get_or_init(|| {
                self.format()
                    .references(self.doc.original(), self.doc.index())
            })
            .as_deref()
    }

    /// What of the file as opened is in a shape the editor doesn't know, a line each in English
    /// for the log: a game update or another tool may have changed it, so edits may miss. None
    /// for one it knows.
    pub fn unfamiliar(&self) -> Vec<String> {
        self.format().unfamiliar(&self.doc, self.opened_links())
    }

    /// How the session's own file stands against the stamp taken when it was opened or last
    /// saved. A document never saved has no file, so it is [`DiskChange::Unchanged`], and so is
    /// a file the system will not give the details of, which a save refuses.
    pub fn disk_change(&self) -> DiskChange {
        let now = self.path().map(DiskStamp::read);
        now.and_then(Result::ok)
            .map_or(DiskChange::Unchanged, |now| self.against(now))
    }

    /// How the session's own file, found as `now`, stands against its stamp.
    fn against(&self, now: Option<DiskStamp>) -> DiskChange {
        match (self.stamp, now) {
            (_, None) => DiskChange::Gone,
            (Some(recorded), Some(now)) if recorded != now => DiskChange::Changed,
            _ => DiskChange::Unchanged,
        }
    }

    /// `e`, which stopped a write of this document, saying that its edits are open when it has
    /// any.
    fn edits_open(&self, e: document::Error) -> document::Error {
        match e {
            document::Error::Archive(e) if self.is_dirty() => e.with_edits_open().into(),
            e => e,
        }
    }
}

/// The stamp of the file at `path`; `None` too when the system will not give its details, and
/// then the next save has nothing to check it against.
fn stamp(path: &Path) -> Option<DiskStamp> {
    DiskStamp::read(path).ok().flatten()
}

/// What the caller of a save has agreed to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SaveConsent {
    /// Write over a file something else changed, which becomes the backup like any other.
    pub force: bool,
    /// Write the links the edits left disagreeing, when none is known to break the game.
    pub mismatches: bool,
}

/// How the open document's file stands against the session's record of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiskChange {
    /// As opened or last saved, or no file to compare.
    Unchanged,
    /// Something else wrote it since.
    Changed,
    /// Nothing is at its path any more.
    Gone,
}

/// Whether `a` and `b` name one file, there or not, however each is spelled (on Windows,
/// whatever its case).
fn same_file(a: &Path, b: &Path) -> bool {
    resolved(a) == resolved(b)
}

/// `path` as the file system spells it. A file that is not there goes by its folder's
/// spelling, with its own name in one case on Windows.
fn resolved(path: &Path) -> PathBuf {
    if let Ok(path) = fs::canonicalize(path) {
        return path;
    }
    let one_case = |text: &OsStr| match cfg!(windows) {
        true => OsString::from(text.to_string_lossy().to_lowercase()),
        false => text.to_owned(),
    };
    let folder = path.parent().filter(|p| !p.as_os_str().is_empty());
    match (
        fs::canonicalize(folder.unwrap_or(Path::new("."))),
        path.file_name(),
    ) {
        (Ok(folder), Some(name)) => folder.join(one_case(name)),
        _ => one_case(path.as_os_str()).into(),
    }
}
