//! The backups a save leaves beside the file: `<file name>.bak-YYYYmmdd-HHMMSS[-n]`, capped
//! per file at the original, the newest few and a spread of the rest. One the player asked to
//! keep has `-kept` after that and is outside the cap. Listing them, putting one back, keeping
//! one, and what [`records`] keeps of why each was made.

mod records;

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tempfile::TempPath;
use time::macros::format_description;
use time::{Date, Duration, Month, OffsetDateTime, PrimitiveDateTime, Time};
use ts_rs::TS;

use crate::archive::{self, Place, SaveMeta};
use crate::document::{self, SaveOutcome};
use crate::message::Message;
use crate::paths::{self, Case};

pub use records::{Unrecorded, record};

pub(crate) const NEWEST: usize = 3;
pub(crate) const SPREAD: usize = 4;

/// How many backups of a file pruning leaves, besides those the player asked to keep.
pub const BACKUP_CAP: usize = 1 + SPREAD + NEWEST;

/// What stands between a file's name and its backup's stamp.
const MARKER: &str = ".bak-";

/// What follows the stamp of a backup the player asked to keep.
const KEPT: &str = "-kept";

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

/// Refuse to write to `path` when it is named as a backup: that would replace a version the
/// player means to keep, and make backups of it.
pub(crate) fn check_name(path: &Path) -> Result<(), document::Error> {
    match path.file_name().and_then(split) {
        Some(_) => Err(document::Error::BackupName {
            path: path.to_path_buf(),
        }),
        None => Ok(()),
    }
}

/// `path`'s file name as text.
pub(crate) fn name_of(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// When a backup was made, by the clock on the wall, and its place among those of that second.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Stamp {
    at: PrimitiveDateTime,
    n: u32,
}

impl Stamp {
    fn text(self) -> String {
        self.at
            .format(format_description!(
                "[year]-[month]-[day]T[hour]:[minute]:[second]"
            ))
            .unwrap_or_default()
    }

    /// `YYYYmmdd-HHMMSS` or `YYYYmmdd-HHMMSS-N`.
    fn parse(stamp: &str) -> Option<Self> {
        let (date, rest) = stamp.split_at_checked(8)?;
        let (clock, rest) = rest.strip_prefix('-')?.split_at_checked(6)?;
        if !date
            .bytes()
            .chain(clock.bytes())
            .all(|b| b.is_ascii_digit())
        {
            return None;
        }
        let n = match rest {
            "" => 0,
            suffix => suffix
                .strip_prefix('-')
                .filter(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))?
                .parse()
                .ok()?,
        };
        let field = |s: &str| s.parse::<u8>().ok();
        let date = Date::from_calendar_date(
            date[..4].parse().ok()?,
            Month::try_from(field(&date[4..6])?).ok()?,
            field(&date[6..])?,
        )
        .ok()?;
        let time = Time::from_hms(
            field(&clock[..2])?,
            field(&clock[2..4])?,
            field(&clock[4..])?,
        )
        .ok()?;
        Some(Self {
            at: PrimitiveDateTime::new(date, time),
            n,
        })
    }
}

struct Backup {
    stamp: Stamp,
    kept: bool,
    path: PathBuf,
}

pub(crate) fn path_for(path: &Path) -> PathBuf {
    let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
    free_name(
        path,
        PrimitiveDateTime::new(now.date(), now.time().truncate_to_second()),
    )
}

/// The name of a backup of `path` made at `now`, which none of its backups has, kept or not.
fn free_name(path: &Path, now: PrimitiveDateTime) -> PathBuf {
    let made: Vec<Stamp> = of(path).iter().map(|backup| backup.stamp).collect();
    let Stamp { at, mut n } = next_stamp(now, &made);
    let stamp = at
        .format(format_description!(
            "[year][month][day]-[hour][minute][second]"
        ))
        .unwrap_or_else(|_| "unknown".to_owned());
    let base = path.file_name().map(|n| n.to_owned()).unwrap_or_default();
    // Never reuse a backup name: a second save in the same second must not
    // overwrite the only copy of the original. Nor one whose stamp a kept backup
    // has, which could then not be let go.
    loop {
        let mut name = base.clone();
        name.push(format!("{MARKER}{stamp}"));
        if n > 0 {
            name.push(format!("-{n}"));
        }
        let mut kept = name.clone();
        kept.push(KEPT);
        let candidate = path.with_file_name(name);
        if !candidate.exists() && !path.with_file_name(kept).exists() {
            return candidate;
        }
        n += 1;
    }
}

/// The stamp of a backup made at `now`, after those `made`, earliest first. A clock put back,
/// for the end of summer time or a journey, must not order it before the original, which
/// pruning knows only as the earliest. A latest stamp more than a day ahead is a clock that
/// was wrong then, and is followed only when `now` would come before the earliest.
fn next_stamp(now: PrimitiveDateTime, made: &[Stamp]) -> Stamp {
    match made {
        [earliest, .., latest] | [earliest @ latest]
            if latest.at >= now && (latest.at - now <= Duration::DAY || now <= earliest.at) =>
        {
            Stamp {
                at: latest.at,
                n: latest.n.saturating_add(1),
            }
        }
        _ => Stamp { at: now, n: 0 },
    }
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

/// The backups of `path`, earliest first. Of two with one stamp the one not kept is first, so
/// what is marked as the original is what [`prune`] takes for it.
fn of(path: &Path) -> Vec<Backup> {
    let Some(name) = path.file_name() else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(paths::folder_of(path)) else {
        return Vec::new();
    };
    let entries: Vec<(OsString, fs::DirEntry)> = entries
        .filter_map(Result::ok)
        .map(|entry| (entry.file_name(), entry))
        .collect();
    let there = |name: &OsStr| entries.iter().any(|(entry, _)| entry == name);
    let mut backups: Vec<Backup> = entries
        .iter()
        .filter(|(_, entry)| entry.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|(file_name, entry)| {
            let named = split(file_name)?;
            is_of(Case::HERE, named.base, name, there).then(|| Backup {
                stamp: named.stamp,
                kept: named.kept,
                path: entry.path(),
            })
        })
        .collect();
    backups.sort_by_key(|backup| (backup.stamp, backup.kept));
    backups
}

/// Whether a backup of `base` is one of the file called `name`, in a folder where `there`
/// says which names it holds. A folder can tell case apart where the system does not, and then
/// a base spelled another way is another file's if both files are there.
fn is_of(case: Case, base: &str, name: &OsStr, there: impl Fn(&OsStr) -> bool) -> bool {
    let base = OsStr::new(base);
    base == name || (case.same_name(base, name) && !(there(base) && there(name)))
}

/// The stamp of `backup` when it is named and placed as a backup of the file at `path`.
fn stamp_of(path: &Path, backup: &Path) -> Option<Stamp> {
    let Named { base, stamp, .. } = split(backup.file_name()?)?;
    let folder = paths::folder_of(path);
    let there = |name: &OsStr| {
        fs::read_dir(folder)
            .is_ok_and(|mut entries| entries.any(|e| e.is_ok_and(|e| e.file_name() == name)))
    };
    let beside = paths::same_file(folder, paths::folder_of(backup));
    (beside && is_of(Case::HERE, base, path.file_name()?, there)).then_some(stamp)
}

/// `backup` under the name it has when kept or when not, which may be the one it has now;
/// `None` when it is not named as a backup.
fn renamed(backup: &Path, keep: bool) -> Option<PathBuf> {
    let named = split(backup.file_name()?)?;
    if named.kept == keep {
        return Some(backup.to_path_buf());
    }
    let mark = if keep { KEPT } else { "" };
    Some(backup.with_file_name(format!("{}{mark}", named.unmarked)))
}

/// The path `backup` has now: the one [`keep`] gave it, or gave back, when only that is there.
pub(crate) fn standing(backup: &Path) -> PathBuf {
    let other = || {
        let kept = split(backup.file_name()?)?.kept;
        renamed(backup, !kept).filter(|other| other.exists())
    };
    match backup.exists() {
        true => backup.to_path_buf(),
        false => other().unwrap_or_else(|| backup.to_path_buf()),
    }
}

/// A backup's file name read apart.
struct Named<'n> {
    /// The name of the file it is a backup of.
    base: &'n str,
    stamp: Stamp,
    /// Whether [`KEPT`] ends the name.
    kept: bool,
    /// The name without [`KEPT`].
    unmarked: &'n str,
}

/// `name` read as a backup's.
fn split(name: &OsStr) -> Option<Named<'_>> {
    let mut name = name.to_str()?;
    if cfg!(windows) {
        // Windows drops these from the end of a name it is given.
        name = name.trim_end_matches(['.', ' ']);
    }
    let spelled = match Case::HERE {
        Case::Blind => name.to_ascii_lowercase(),
        Case::Sensitive => name.to_owned(),
    };
    let at = spelled.rfind(MARKER)?;
    let kept = spelled.ends_with(KEPT);
    let unmarked = match kept {
        true => &name[..name.len() - KEPT.len()],
        false => name,
    };
    Some(Named {
        base: &name[..at],
        stamp: Stamp::parse(unmarked.get(at + MARKER.len()..)?)?,
        kept,
        unmarked,
    })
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

#[cfg(test)]
mod tests {
    use super::*;

    fn stamp(text: &str) -> Stamp {
        Stamp::parse(text).unwrap_or_else(|| panic!("{text} is no stamp"))
    }

    #[test]
    fn a_clock_put_back_still_stamps_a_backup_after_the_latest() {
        let now = "20261025-021000";
        let cases: [(&[&str], &str); 7] = [
            (&[], now),
            (&["20261025-015900"], now),
            (&[now], "20261025-021000-1"),
            (&["20261025-025500-2"], "20261025-025500-3"),
            (&["20261001-000000", "20271025-000000"], now),
            (&["20271025-000000"], "20271025-000000-1"),
            (
                &["20271025-000000", "20271101-000000-4"],
                "20271101-000000-5",
            ),
        ];
        for (made, next) in cases {
            let stamps: Vec<Stamp> = made.iter().copied().map(stamp).collect();
            assert!(
                next_stamp(stamp(now).at, &stamps) == stamp(next),
                "after {made:?}"
            );
        }
    }

    #[test]
    fn a_new_backup_takes_no_stamp_a_kept_one_has() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("spiral.txt");
        let backup = |stamp: &str| dir.path().join(format!("spiral.txt.bak-{stamp}"));
        // The latest is from a clock that was wrong, so its stamp is not followed.
        for stamp in ["20200101-000000", "20261208-204000-kept", "21000101-000000"] {
            fs::write(backup(stamp), b"").unwrap();
        }
        let now = stamp("20261208-204000").at;
        assert_eq!(free_name(&path, now), backup("20261208-204000-1"));

        fs::write(backup("20261208-204000-1-kept"), b"").unwrap();
        assert_eq!(free_name(&path, now), backup("20261208-204000-2"));
    }

    #[test]
    fn a_name_in_another_case_is_another_files_only_when_both_files_are_there() {
        for (case, base, there, ours) in [
            (
                Case::Blind,
                "spiral.txt",
                ["spiral.txt", "Spiral.txt"],
                true,
            ),
            (
                Case::Blind,
                "Spiral.txt",
                ["spiral.txt", "Spiral.txt"],
                false,
            ),
            (Case::Blind, "Spiral.txt", ["Spiral.txt", "a.txt"], true),
            (Case::Blind, "Spiral.txt", ["spiral.txt", "a.txt"], true),
            (Case::Blind, "a.txt", ["spiral.txt", "a.txt"], false),
            (
                Case::Sensitive,
                "Spiral.txt",
                ["Spiral.txt", "a.txt"],
                false,
            ),
        ] {
            let there = |name: &OsStr| there.iter().any(|entry| *entry == name);
            assert_eq!(
                is_of(case, base, OsStr::new("spiral.txt"), there),
                ours,
                "{case:?} {base}"
            );
        }
    }
}
