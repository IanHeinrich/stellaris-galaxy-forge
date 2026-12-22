//! Why each backup was made and what the save that made it changed, in one JSON file the
//! caller keeps among the app's own data, never beside the player's saves. A record is a
//! convenience: a file that is missing or damaged holds none, and the backups list without.

use std::ffi::OsStr;
use std::fs;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;

use super::{BackupRecord, MARKER};
use crate::document::SaveOutcome;
use crate::paths::{self, Case};

/// How many changes of one save are kept.
const CHANGES: usize = 200;

/// How many records are kept, the oldest going first.
const RECORDS: usize = 1_000;

/// Held from reading the file to writing it, so two saves at once both land in it.
static REWRITING: Mutex<()> = Mutex::new(());

/// A record as the file holds it.
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Stored {
    /// See [`key`].
    backup: String,
    /// The backup's length. One of another length is another file given the name since.
    size: u64,
    /// Whether the file had no other backup when this one was made.
    pub(super) first: bool,
    #[serde(flatten)]
    pub(super) record: BackupRecord,
}

/// The file's records, oldest first. One this version cannot read, as a later one may write,
/// is passed over.
#[derive(Deserialize)]
struct File {
    records: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Entry {
    Known(Stored),
    Unknown(IgnoredAny),
}

/// The records of one file's backups.
#[derive(Default)]
pub(super) struct Known(Vec<Stored>);

impl Known {
    /// The record of `backup`, `size` bytes long.
    pub(super) fn take(&mut self, backup: &Path, size: u64) -> Option<Stored> {
        let key = key(backup);
        let at = self
            .0
            .iter()
            .position(|stored| stored.size == size && same(&stored.backup, &key))?;
        Some(self.0.swap_remove(at))
    }
}

/// What a save leaves to record, taken as soon as it lands, before another save changes which
/// backups there are. Writing it rewrites the whole file, which a caller can leave for later,
/// each save in turn.
pub struct Unrecorded {
    /// The file saved.
    path: PathBuf,
    /// `None` when the save made no backup.
    made: Option<Stored>,
}

impl Unrecorded {
    pub fn of(outcome: &SaveOutcome) -> io::Result<Self> {
        let made = outcome.backup.as_ref().map(|backup| {
            Ok::<_, io::Error>(Stored {
                backup: key(backup),
                size: fs::metadata(backup)?.len(),
                first: super::of(&outcome.path).len() == 1,
                record: BackupRecord {
                    cause: outcome.cause.clone(),
                    changes: outcome.changes.iter().take(CHANGES).cloned().collect(),
                    more: outcome.changes.len().saturating_sub(CHANGES),
                },
            })
        });
        Ok(Self {
            path: outcome.path.clone(),
            made: made.transpose()?,
        })
    }

    /// Keep it in the file at `records`, with the records of the same file's backups that were
    /// renamed moved to their new names and those of backups that are gone dropped. An error
    /// leaves the file as it was and says nothing of the save, which has landed.
    pub fn write(self, records: &Path) -> io::Result<()> {
        let _rewriting = rewriting();
        let mut all = read(records)?;
        let made = self.made.is_some();
        if let Some(made) = self.made {
            all.retain(|stored| !same(&stored.backup, &made.backup));
            all.push(made);
        }
        // After the new one is in, because its backup may have been renamed since the save.
        if !follow_backups(&mut all, &self.path) && !made {
            return Ok(());
        }
        all.drain(..all.len().saturating_sub(RECORDS));
        write(records, &all)
    }
}

/// Keep in the file at `records` why `outcome` made its backup and what it changed, at once.
pub fn record(records: &Path, outcome: &SaveOutcome) -> io::Result<()> {
    Unrecorded::of(outcome)?.write(records)
}

/// The records in the file at `records` of the backups of the file at `path`, those of
/// backups that were renamed or are gone being moved or dropped in it.
pub(super) fn of(records: &Path, path: &Path) -> Known {
    let _rewriting = rewriting();
    let Ok(mut all) = read(records) else {
        return Known::default();
    };
    if follow_backups(&mut all, path) {
        let _ = write(records, &all);
    }
    let file = key(path);
    all.retain(|stored| stored.is_of(&file));
    Known(all)
}

impl Stored {
    /// Whether the backup is one of the file whose [`key`] is `file`.
    fn is_of(&self, file: &str) -> bool {
        self.backup
            .rsplit_once(MARKER)
            .is_some_and(|(of, _)| same(of, file))
    }

    /// Whether the backup is still there.
    fn stands(&self) -> bool {
        match fs::metadata(&self.backup) {
            Ok(meta) => meta.len() == self.size,
            Err(e) => e.kind() != io::ErrorKind::NotFound,
        }
    }

    /// The [`key`] of the backup since [`super::keep`] renamed it; `None` when it did not.
    fn moved(&self) -> Option<String> {
        let renames = [true, false].map(|keep| super::renamed(Path::new(&self.backup), keep));
        let is_it = |to: &PathBuf| fs::metadata(to).is_ok_and(|meta| meta.len() == self.size);
        let to = renames.into_iter().flatten().find(is_it)?;
        Some(to.to_string_lossy().into_owned())
    }
}

/// Move the records of `path`'s backups that were kept or let go since to the names they have
/// now, and drop those of backups that are gone; whether there were any. Found by looking and
/// not told by the rename, so one still to be written, or one renamed by hand, follows too. A
/// folder that is away, as on a drive not plugged in, says nothing of its backups.
fn follow_backups(all: &mut Vec<Stored>, path: &Path) -> bool {
    if !paths::folder_of(path).is_dir() {
        return false;
    }
    let file = key(path);
    let standing: Vec<String> = all
        .iter()
        .filter(|stored| stored.is_of(&file) && stored.stands())
        .map(|stored| stored.backup.clone())
        .collect();
    let stands = |backup: &str| standing.iter().any(|other| same(other, backup));
    let mut changed = false;
    all.retain_mut(|stored| {
        if !stored.is_of(&file) || stands(&stored.backup) {
            return true;
        }
        changed = true;
        match stored.moved().filter(|to| !stands(to)) {
            Some(to) => {
                stored.backup = to;
                true
            }
            None => false,
        }
    });
    changed
}

/// `path` in the file system's spelling of its folder, so a file reached another way finds
/// the same records.
fn key(path: &Path) -> String {
    let folder = paths::folder_of(path);
    let folder = folder.canonicalize().unwrap_or_else(|_| folder.into());
    folder
        .join(path.file_name().unwrap_or_default())
        .to_string_lossy()
        .into_owned()
}

fn same(a: &str, b: &str) -> bool {
    Case::HERE.same_name(OsStr::new(a), OsStr::new(b))
}

fn rewriting() -> MutexGuard<'static, ()> {
    REWRITING.lock().unwrap_or_else(|held| held.into_inner())
}

/// Every record in the file. Only a file that is there and cannot be read is an error, so it
/// is not written over.
fn read(file: &Path) -> io::Result<Vec<Stored>> {
    let bytes = match fs::read(file) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let entries = serde_json::from_slice(&bytes).map_or_else(|_| Vec::new(), |f: File| f.records);
    Ok(entries
        .into_iter()
        .filter_map(|entry| match entry {
            Entry::Known(stored) => Some(stored),
            Entry::Unknown(_) => None,
        })
        .collect())
}

fn write(file: &Path, all: &[Stored]) -> io::Result<()> {
    #[derive(Serialize)]
    struct File<'a> {
        records: &'a [Stored],
    }
    let folder = paths::folder_of(file);
    fs::create_dir_all(folder)?;
    let tmp = NamedTempFile::new_in(folder)?;
    let mut out = BufWriter::new(tmp.as_file());
    serde_json::to_writer(&mut out, &File { records: all })?;
    out.flush()?;
    drop(out);
    tmp.as_file().sync_all()?;
    tmp.persist(file).map_err(|e| e.error)?;
    Ok(())
}
