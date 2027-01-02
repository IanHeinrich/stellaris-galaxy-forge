//! What a backup is called, and which files beside a save are its backups.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};

use time::macros::format_description;
use time::{Date, Duration, Month, OffsetDateTime, PrimitiveDateTime, Time};

#[cfg(doc)]
use super::{keep, prune};
use crate::document;
use crate::paths::{self, Case};

/// What stands between a file's name and its backup's stamp.
pub(super) const MARKER: &str = ".bak-";

/// What follows the stamp of a backup the player asked to keep.
const KEPT: &str = "-kept";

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

/// When a backup was made, by the clock on the wall, and its place among those of that second.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Stamp {
    pub(super) at: PrimitiveDateTime,
    n: u32,
}

impl Stamp {
    pub(super) fn text(self) -> String {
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

pub(super) struct Backup {
    pub(super) stamp: Stamp,
    pub(super) kept: bool,
    pub(super) path: PathBuf,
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

/// The backups of `path`, earliest first. Of two with one stamp the one not kept is first, so
/// what is marked as the original is what [`prune`] takes for it.
pub(super) fn of(path: &Path) -> Vec<Backup> {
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
pub(super) fn stamp_of(path: &Path, backup: &Path) -> Option<Stamp> {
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
pub(super) fn renamed(backup: &Path, keep: bool) -> Option<PathBuf> {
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
