//! The backups beside a saved file: listing them, putting one back, opening a copy of one and
//! keeping one.

use std::path::Path;

use sgf_core::backup::{self, BackupRow};
use sgf_core::paths;
use sgf_core::session::Session;
use sgf_core::views::{OpenResult, ProgressPhase, SgfError};
use tauri::{AppHandle, Manager, Runtime};

use super::session::{any_session, install};
use super::{DONE, START, blocking, file_name, progress, timed, with_session};
use crate::state::backups::BackupRecords;
use crate::views::Restored;
use crate::watch::document as watched;

/// The backups of the file at `path`, newest first, each with what is recorded of the save that
/// made it; none for a file never saved over.
#[tauri::command]
pub async fn list_backups<R: Runtime>(
    app: AppHandle<R>,
    path: String,
) -> Result<Vec<BackupRow>, SgfError> {
    blocking(move || {
        let records = app.state::<BackupRecords>().flushed();
        backup::list(Path::new(&path), records.as_deref())
    })
    .await
}

/// Put `backup`, one of the backups of the file at `path`, back as that file, which becomes a
/// backup itself. When it is the open document's own file, the session is read again from it
/// under the same lock, so the watcher never sees a change of someone else's; that refuses with
/// an `Op` error over unsaved edits, unless `discard`. Emits `sgf://progress`.
#[tauri::command]
pub async fn restore_backup<R: Runtime>(
    app: AppHandle<R>,
    path: String,
    backup: String,
    discard: bool,
) -> Result<Restored, SgfError> {
    progress(&app, ProgressPhase::Write, START);
    let task_app = app.clone();
    let what = format!("Restore {} from {}", file_name(&path), file_name(&backup));
    let work = with_session(app.clone(), move |mut guard| {
        let (path, backup) = (Path::new(&path), Path::new(&backup));
        let report = |fraction| progress(&task_app, ProgressPhase::Write, fraction);
        let records = task_app.state::<BackupRecords>();
        let (outcome, own) = match guard.as_mut_without_edits() {
            Some(session) if holds(session, path) => {
                (session.restore(backup, discard, report)?, Some(session))
            }
            Some(session) => (session.restore_other(path, backup, report)?, None),
            None => (backup::restore(path, backup, report)?, None),
        };
        records.record(&outcome);
        let opened = own.map(|session| session.open_result()).transpose()?;
        if opened.is_some() {
            guard.reread();
        }
        Ok(Restored {
            written: outcome.written,
            opened,
        })
    });
    let restored = timed(&app, what, work, |_| "done").await?;
    if let Some(opened) = &restored.opened {
        watched::follow(&app, opened.path.as_deref().map(Path::new));
    }
    progress(&app, ProgressPhase::Done, DONE);
    Ok(restored)
}

/// Open `backup`, one of the backups of the file at `path`, as a copy with no file of its own,
/// replacing any open document. The backup is only read. Emits `sgf://progress`.
#[tauri::command]
pub async fn open_backup_copy<R: Runtime>(
    app: AppHandle<R>,
    path: String,
    backup: String,
) -> Result<OpenResult, SgfError> {
    let what = format!("Open a copy of {}", file_name(&backup));
    let copy = move |_| Ok((Session::open_copy(path, backup)?, Vec::new()));
    install(app, what, any_session, copy).await
}

/// Keep `backup` whatever a save prunes, or let it be pruned again, by its name; its path from
/// then on. Holds the session lock as a save of the open file does, so that no such save is
/// making or pruning backups meanwhile, nor about to record the one renamed.
#[tauri::command]
pub async fn keep_backup<R: Runtime>(
    app: AppHandle<R>,
    backup: String,
    keep: bool,
) -> Result<String, SgfError> {
    with_session(app, move |mut held| {
        let backup = Path::new(&backup);
        let renamed = backup::keep(backup, keep)?;
        held.backup_renamed(backup, &renamed);
        Ok(renamed.to_string_lossy().into_owned())
    })
    .await
}

/// Whether `session`'s own file is the one at `path`.
fn holds(session: &Session, path: &Path) -> bool {
    session
        .path()
        .is_some_and(|own| paths::same_file(own, path))
}
