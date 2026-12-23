//! The files of the log folder: `galaxy-forge-<UTC time>.log` for each run, and beside one a
//! `.crashed` mark from the run's first panic until it ends as it should.

use std::collections::VecDeque;
use std::fmt;
use std::fs::{File, OpenOptions, TryLockError};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How many files are kept, this run's among them.
pub const KEPT_FILES: usize = 5;
const PREFIX: &str = "galaxy-forge-";
const LOG: &str = "log";
const CRASHED: &str = "crashed";
/// How many names are tried, each a millisecond on, when other runs started just now.
const TRIES: u32 = 100;

/// A new file in `folder` that no other run writes; `None` when it cannot be made.
pub fn create(folder: &Path) -> Option<(PathBuf, File)> {
    std::fs::create_dir_all(folder).ok()?;
    let now = SystemTime::now();
    for later in 0..TRIES {
        let time = Utc::of(now + Duration::from_millis(later.into()));
        let path = folder.join(format!("{PREFIX}{}.{LOG}", time.in_a_name()));
        match OpenOptions::new().append(true).create_new(true).open(&path) {
            Ok(file) => return Some((path, file)),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(_) => return None,
        }
    }
    None
}

/// Delete all but the newest [`KEPT_FILES`] logs.
pub fn prune(folder: &Path) {
    let mut logs = ours(folder, LOG);
    logs.sort();
    for old in logs.iter().rev().skip(KEPT_FILES) {
        let _ = std::fs::remove_file(old);
    }
}

/// The newest log in `folder` other than `own`.
pub fn newest_but(folder: &Path, own: Option<&Path>) -> Option<PathBuf> {
    let logs = ours(folder, LOG).into_iter();
    logs.filter(|path| Some(path.as_path()) != own).max()
}

pub fn mark_of(log: &Path) -> PathBuf {
    log.with_extension(CRASHED)
}

/// Mark the run that writes `log` as crashed. The lock tells a later run that this one lives,
/// and the system lets it go however the process ends.
pub fn mark(log: &Path) -> Option<File> {
    let file = File::create(mark_of(log)).ok()?;
    let _ = file.try_lock();
    Some(file)
}

/// The log of the newest run that crashed and is gone, whose mark is taken away.
pub fn take_crashed(folder: &Path) -> Option<PathBuf> {
    let mut logs: Vec<PathBuf> = ours(folder, CRASHED)
        .into_iter()
        .filter(|mark| {
            let file = OpenOptions::new().write(true).open(mark);
            let alive = file.is_ok_and(|f| matches!(f.try_lock(), Err(TryLockError::WouldBlock)));
            !alive && std::fs::remove_file(mark).is_ok()
        })
        .map(|mark| mark.with_extension(LOG))
        .collect();
    logs.sort();
    logs.pop()
}

/// The entries of the log at `path` that a report quotes, oldest first; an indented line belongs
/// to the entry above it.
pub fn last_entries(path: &Path) -> VecDeque<String> {
    let bytes = std::fs::read(path).unwrap_or_default();
    let mut entries: VecDeque<String> = VecDeque::new();
    for line in String::from_utf8_lossy(&bytes).lines() {
        match entries.back_mut() {
            Some(entry) if line.starts_with(' ') => {
                entry.push('\n');
                entry.push_str(line);
            }
            _ => {
                entries.push_back(line.to_owned());
                super::keep_quoted(&mut entries);
            }
        }
    }
    entries
}

fn ours(folder: &Path, extension: &str) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.extension().is_some_and(|found| found == extension))
        .filter(|path| {
            let name = path.file_name().map(|name| name.to_string_lossy());
            name.is_some_and(|name| name.starts_with(PREFIX))
        })
        .collect()
}

/// A time in UTC, written as `2026-12-22 21:54:03Z`.
#[derive(Debug, Clone, Copy)]
pub struct Utc {
    year: u64,
    month: u64,
    day: u64,
    seconds: u64,
    millis: u32,
}

impl Utc {
    pub fn of(time: SystemTime) -> Self {
        let since = time.duration_since(UNIX_EPOCH).unwrap_or_default();
        // The calendar repeats every 400 years of 146,097 days. Years start in March here, so
        // a leap day is the last of its year.
        let days = since.as_secs() / 86_400 + 719_468;
        let (era, day) = (days / 146_097, days % 146_097);
        let year = (day - day / 1_460 + day / 36_524 - day / 146_096) / 365;
        let day = day - (365 * year + year / 4 - year / 100);
        let month = (5 * day + 2) / 153;
        Self {
            year: era * 400 + year + u64::from(month >= 10),
            month: if month < 10 { month + 3 } else { month - 9 },
            day: day - (153 * month + 2) / 5 + 1,
            seconds: since.as_secs() % 86_400,
            millis: since.subsec_millis(),
        }
    }

    fn clock(self) -> (u64, u64, u64) {
        let minutes = self.seconds / 60;
        (minutes / 60, minutes % 60, self.seconds % 60)
    }

    /// The time in digits that sort as it does.
    fn in_a_name(self) -> String {
        let (h, m, s) = self.clock();
        format!(
            "{:04}{:02}{:02}-{h:02}{m:02}{s:02}-{:03}",
            self.year, self.month, self.day, self.millis
        )
    }
}

impl fmt::Display for Utc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (h, m, s) = self.clock();
        let Self {
            year, month, day, ..
        } = self;
        write!(f, "{year:04}-{month:02}-{day:02} {h:02}:{m:02}:{s:02}Z")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_reads_as_its_utc_date() {
        for (seconds, shown) in [
            (0, "1970-01-01 00:00:00Z"),
            (951_782_400, "2000-02-29 00:00:00Z"),
            (1_709_251_199, "2024-02-29 23:59:59Z"),
            (1_735_689_599, "2024-12-31 23:59:59Z"),
            (1_735_689_600, "2025-01-01 00:00:00Z"),
            (4_107_542_400, "2100-03-01 00:00:00Z"),
        ] {
            let time = Utc::of(UNIX_EPOCH + Duration::from_secs(seconds));
            assert_eq!(time.to_string(), shown);
        }
    }
}
