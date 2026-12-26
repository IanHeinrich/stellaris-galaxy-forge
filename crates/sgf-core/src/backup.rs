//! The backups a save leaves beside the file: `<file name>.bak-YYYYmmdd-HHMMSS[-n]`, capped
//! per file at the original, the newest few and a spread of the rest. One the player asked to
//! keep has `-kept` after that and is outside the cap. Listing them, putting one back, keeping
//! one, and what [`records`] keeps of why each was made.

mod names;
mod records;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tempfile::TempPath;
use ts_rs::TS;

use crate::archive::{self, Place, SaveMeta};
use crate::document::{self, SaveOutcome};
use crate::message::Message;
use crate::paths;

use names::{MARKER, Stamp, of, renamed, stamp_of};
pub(crate) use names::{check_name, path_for, standing};
pub use records::{Unrecorded, record};

pub(crate) const NEWEST: usize = 3;
pub(crate) const SPREAD: usize = 4;

/// How many backups of a file pruning leaves, besides those the player asked to keep.
pub const BACKUP_CAP: usize = 1 + SPREAD + NEWEST;

/// The share of the progress a restore reports for reading the backup; writing it takes the
/// rest.
pub(crate) const READ_SHARE: f64 = 0.5;

/// One backup of a file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BackupRow {
    pub path: String,
    pub file_name: String,
    /// When the file stopped being this version, `2026-12-08T20:40:00` by the clock on the
    /// wall then: a name holds no time zone.
    pub replaced: String,
    #[ts(type = "number")]
    pub size: u64,
    pub holds: BackupHolds,
    /// Whether the player asked never to delete it, so pruning passes it over.
    pub kept: bool,
    /// On the earliest backup only.
    pub mark: Option<BackupMark>,
    /// `None` when nothing recorded the save that made this backup.
    pub record: Option<BackupRecord>,
}

/// What a backup holds, told from its first bytes and its `meta`, never its `gamestate`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BackupHolds {
    Save {
        meta: Box<SaveMeta>,
    },
    Scenario,
    /// A save whose header can't be read, or an empty file.
    Unreadable,
}

/// What the earliest backup of a file is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum BackupMark {
    /// The file as it was before it was first saved over.
    Original,
    /// The record says there were older ones, since removed by hand.
    Earliest,
}

/// Why a backup was made, and what the save that made it changed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BackupRecord {
    pub cause: BackupCause,
    /// The first of the changes, in the order they were made.
    pub changes: Vec<Message>,
    /// How many more there were.
    pub more: usize,
}

/// What wrote over a file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BackupCause {
    /// The document opened from it, saved in place.
    Edits,
    /// Another document, saved over it.
    SaveAs {
        /// The file name of that document; `None` for one never saved.
        from: Option<String>,
    },
    /// The document opened from it, after something else had changed the file.
    Overwrite,
    /// One of its backups, put back.
    Restore {
        /// That backup's [`BackupRow::replaced`].
        replaced: String,
    },
}

/// The backups of the file at `path`, newest first, there or not. `records` is the file
/// [`record`] writes; those of backups that are gone are dropped from it.
pub fn list(path: &Path, records: Option<&Path>) -> Vec<BackupRow> {
    let found = of(path);
    let mut known = records
        .map(|file| records::of(file, path))
        .unwrap_or_default();
    let mut rows: Vec<BackupRow> = found
        .into_iter()
        .enumerate()
        .map(|(i, backup)| {
            let size = fs::metadata(&backup.path).map_or(0, |m| m.len());
            let stored = known.take(&backup.path, size);
            let mark = (i == 0).then_some(match &stored {
                Some(stored) if !stored.first => BackupMark::Earliest,
                _ => BackupMark::Original,
            });
            BackupRow {
                path: backup.path.to_string_lossy().into_owned(),
                file_name: name_of(&backup.path),
                replaced: backup.stamp.text(),
                size,
                holds: holds(path, &backup.path, size),
                kept: backup.kept,
                mark,
                record: stored.map(|stored| stored.record),
            }
        })
        .collect();
    rows.reverse();
    rows
}

/// Put `backup`, one of the backups of the file at `path`, back in its place byte for byte,
/// reporting progress as a fraction in `0..=1`. The file there becomes a backup first, so
/// restoring that one undoes this. A file that already matches is left as it is, with no new
/// backup, and one that is gone is written again.
///
/// Refuses with [`document::Error::BackupName`], [`document::Error::NotABackup`] or
/// [`document::Error::BackupUnreadable`] before anything is written. The player had these
/// bytes before, so what is wrong between them, such as a broken link, is never asked about.
///
/// A file open in a session goes through [`Session::restore`](crate::session::Session::restore).
pub fn restore(
    path: &Path,
    backup: &Path,
    progress: impl FnMut(f64),
) -> Result<SaveOutcome, document::Error> {
    restore_sparing(path, backup, None, progress)
}

/// [`restore`], where making room for the new backup leaves the one at `spare` too.
pub(crate) fn restore_sparing(
    path: &Path,
    backup: &Path,
    spare: Option<&Path>,
    mut progress: impl FnMut(f64),
) -> Result<SaveOutcome, document::Error> {
    let backup = BackupFile::read(path, backup)?;
    document::check_file_bytes(&backup.bytes, &backup.path, named_as_save(path))
        .map_err(|e| backup.unreadable(e.message()))?;
    progress(READ_SHARE);
    backup.put_back(path, spare, progress)
}

/// Keep `backup` from [`prune`] for as long as it has the name this gives it, or let it be
/// pruned again; its path from then on. One that is already as asked is left as it is, and its
/// record finds it under either name.
///
/// Refuses with [`document::Error::NoBackup`] what is no backup, and with
/// [`document::Error::BackupNameTaken`] rather than take the place of another one.
pub fn keep(backup: &Path, keep: bool) -> Result<PathBuf, document::Error> {
    let io = |source| document::Error::Io {
        path: backup.to_path_buf(),
        source,
    };
    let no_backup = || document::Error::NoBackup {
        path: backup.to_path_buf(),
    };
    let to = renamed(backup, keep).ok_or_else(no_backup)?;
    if !fs::symlink_metadata(backup).map_err(io)?.is_file() {
        return Err(no_backup());
    }
    if to == backup {
        return Ok(to);
    }
    match rename_new(backup, &to) {
        Ok(()) => Ok(to),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            Err(document::Error::BackupNameTaken { path: to })
        }
        Err(e) => Err(io(e)),
    }
}

/// Rename the file at `from` to `to`, refused with [`io::ErrorKind::AlreadyExists`] when
/// something has that name, which [`fs::rename`] would replace.
fn rename_new(from: &Path, to: &Path) -> io::Result<()> {
    let permissions = fs::metadata(from)?.permissions();
    let mut moving = TempPath::try_from_path(from)?;
    // The file is no temporary one, so dropping this must not delete it.
    moving.disable_cleanup(true);
    let (at, moved) = match moving.persist_noclobber(to) {
        Ok(()) => (to, Ok(())),
        Err(e) => (from, Err(e.error)),
    };
    if cfg!(windows) {
        // The move clears the attributes, and a refused one leaves the file marked temporary.
        let _ = fs::set_permissions(at, permissions);
    }
    moved
}

/// A backup read whole, so the bytes checked are the bytes written.
pub(crate) struct BackupFile {
    pub(crate) path: PathBuf,
    pub(crate) bytes: Vec<u8>,
    stamp: Stamp,
}

impl BackupFile {
    /// Read `backup`, refused unless it is one of the backups of the file at `path`, which is
    /// no backup itself. One that [`keep`] renamed meanwhile is read under its other name.
    pub(crate) fn read(path: &Path, backup: &Path) -> Result<Self, document::Error> {
        check_name(path)?;
        let stamp = stamp_of(path, backup).ok_or_else(|| document::Error::NotABackup {
            path: path.to_path_buf(),
            backup: backup.to_path_buf(),
        })?;
        let path = standing(backup);
        match fs::read(&path) {
            Ok(bytes) => Ok(Self { path, bytes, stamp }),
            Err(source) => Err(document::Error::Io { path, source }),
        }
    }

    /// The refusal of this backup, which `detail` says what is wrong with.
    pub(crate) fn unreadable(&self, detail: Message) -> document::Error {
        document::Error::BackupUnreadable {
            path: self.path.clone(),
            detail,
        }
    }

    /// Write the bytes to `path`, reporting the second part of a restore's progress. Making room
    /// for the new backup leaves this one and the one at `spare`.
    pub(crate) fn put_back(
        &self,
        path: &Path,
        spare: Option<&Path>,
        mut progress: impl FnMut(f64),
    ) -> Result<SaveOutcome, document::Error> {
        let cause = BackupCause::Restore {
            replaced: self.stamp.text(),
        };
        let progress = |f| progress(READ_SHARE + f * (1.0 - READ_SHARE));
        let spare: Vec<&Path> = spare.into_iter().chain([self.path.as_path()]).collect();
        let place = Place::new(path)?.sparing(&spare);
        let written = archive::write_bytes_with(&place, &self.bytes, progress)?;
        Ok(SaveOutcome::of(path, cause, written))
    }
}

/// `path`'s file name as text.
pub(crate) fn name_of(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Delete the backups of `path` in excess of [`BACKUP_CAP`], thinning the densest stretch first.
/// Those the player asked to keep are neither deleted nor counted. `spare` are ones to leave,
/// whatever their place, and fewer than [`SPREAD`].
pub(crate) fn prune(path: &Path, spare: &[&Path]) {
    let mut backups = of(path);
    backups.retain(|backup| !backup.kept);
    if backups.len() <= BACKUP_CAP {
        return;
    }
    // The original is the only copy of what the user started from, and the newest are
    // what they most likely want back, so only the stretch between them is thinned.
    let recent = backups.split_off(backups.len() - NEWEST);
    let original = backups.remove(0);
    let mut middle = backups;
    while middle.len() > SPREAD {
        let gap = |i: usize| {
            let before = if i == 0 { &original } else { &middle[i - 1] };
            let after = middle.get(i + 1).unwrap_or(&recent[0]);
            after.stamp.at - before.stamp.at
        };
        let densest = (0..middle.len())
            .filter(|&i| {
                let path = &middle[i].path;
                !spare.iter().any(|spared| paths::same_file(spared, path))
            })
            .min_by_key(|&i| gap(i))
            .expect("the middle holds more than the ones spared");
        let _ = fs::remove_file(middle.remove(densest).path);
    }
}

/// Whether the file at `path` is named as a save.
fn named_as_save(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("sav"))
}

/// What `backup`, `size` bytes long, holds, being of the file at `path`.
fn holds(path: &Path, backup: &Path, size: u64) -> BackupHolds {
    if document::is_save_file(backup) {
        return match archive::read_meta_only(backup) {
            Ok(meta) => BackupHolds::Save {
                meta: Box::new(meta),
            },
            Err(_) => BackupHolds::Unreadable,
        };
    }
    match named_as_save(path) || size == 0 {
        true => BackupHolds::Unreadable,
        false => BackupHolds::Scenario,
    }
}
