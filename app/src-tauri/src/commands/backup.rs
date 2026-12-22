//! The backups beside a saved file: listing them and putting one back.

use std::path::Path;

use sgf_core::backup::{self, BackupRow};
use sgf_core::paths;
use sgf_core::session::Session;
use sgf_core::views::{ProgressPhase, SgfError};
use tauri::{AppHandle, Manager, Runtime};

use super::{DONE, START, io_error, progress, with_session};
use crate::state::BackupRecords;
use crate::views::Restored;
use crate::watch::document as watched;

/// The backups of the file at `path`, newest first, each with what is recorded of the save that
/// made it; none for a file never saved over.
#[tauri::command]
pub async fn list_backups<R: Runtime>(
    app: AppHandle<R>,
    path: String,
) -> Result<Vec<BackupRow>, SgfError> {
    tauri::async_runtime::spawn_blocking(move || {
        let records = app.state::<BackupRecords>().flushed();
        backup::list(Path::new(&path), records.as_deref())
    })
    .await
    .map_err(io_error)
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
    let restored = with_session(app.clone(), move |mut guard| {
        let (path, backup) = (Path::new(&path), Path::new(&backup));
        let report = |fraction| progress(&task_app, ProgressPhase::Write, fraction);
        let records = task_app.state::<BackupRecords>();
        let Some(session) = guard.as_mut().filter(|session| holds(session, path)) else {
            let outcome = backup::restore(path, backup, report)?;
            records.record(&outcome);
            return Ok(Restored {
                written: outcome.written,
                opened: None,
            });
        };
        let outcome = session.restore(backup, discard, report)?;
        records.record(&outcome);
        Ok(Restored {
            written: outcome.written,
            opened: Some(session.open_result()?),
        })
    })
    .await?;
    if let Some(opened) = &restored.opened {
        watched::follow(&app, opened.path.as_deref().map(Path::new));
    }
    progress(&app, ProgressPhase::Done, DONE);
    Ok(restored)
}

/// Whether `session`'s own file is the one at `path`.
fn holds(session: &Session, path: &Path) -> bool {
    session
        .path()
        .is_some_and(|own| paths::same_file(own, path))
}
