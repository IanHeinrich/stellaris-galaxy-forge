//! `sgf backups` and `sgf restore`: the backups saving over a file leaves beside it, and
//! putting one back.

use std::path::{Path, PathBuf};

use sgf_core::backup::{self, BackupHolds, BackupMark, BackupRow};

use super::{Outcome, Run};

/// Print the backups of the file at `doc`, newest first; a file that is gone lists its own.
pub fn list(doc: &Path) -> Run {
    let rows = backup::list(doc, None);
    if rows.is_empty() {
        println!("backups: {} has none", doc.display());
        return Ok(match doc.is_file() {
            true => Outcome::Ok,
            false => Outcome::Failed,
        });
    }
    for row in &rows {
        println!("{}", line(row));
    }
    Ok(Outcome::Ok)
}

/// Put `backup`, a path or the file name of a backup beside `doc`, back as `doc`.
pub fn restore(doc: &Path, backup: &Path) -> Run {
    let backup = beside(doc, backup);
    let outcome = backup::restore(doc, &backup, |_| {})?;
    if !outcome.written {
        println!("{} already matches this backup", doc.display());
        return Ok(Outcome::Ok);
    }
    println!("restored {} from {}", doc.display(), backup.display());
    if let Some(displaced) = &outcome.backup {
        println!("backup {}", displaced.display());
    }
    Ok(Outcome::Ok)
}

/// `backup`, looked for beside `doc` when it is a file name alone, as `sgf backups` prints it.
fn beside(doc: &Path, backup: &Path) -> PathBuf {
    match backup.parent() {
        Some(folder) if folder.as_os_str().is_empty() => doc.with_file_name(backup),
        _ => backup.to_path_buf(),
    }
}

fn line(row: &BackupRow) -> String {
    let holds = match &row.holds {
        BackupHolds::Save { meta } => format!("{} {}", meta.name, meta.date),
        BackupHolds::Scenario => "scenario".to_owned(),
        BackupHolds::Unreadable => "can't be read".to_owned(),
    };
    let mark = match row.mark {
        Some(BackupMark::Original) => ", original",
        Some(BackupMark::Earliest) => ", earliest",
        None => "",
    };
    let kept = if row.kept { ", never deleted" } else { "" };
    format!(
        "{}: replaced {}, {holds}, {:.1} MB{mark}{kept}",
        row.file_name,
        row.replaced.replace('T', " "),
        row.size as f64 / 1e6
    )
}
