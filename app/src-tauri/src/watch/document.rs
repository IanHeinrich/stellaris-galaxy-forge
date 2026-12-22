//! Watching the open document's file. A settled change is checked against the session's stamp,
//! which the app's own saves keep current, so they are never reported.

use std::path::Path;

use sgf_core::session::DiskChange;
use tauri::{AppHandle, Emitter, Manager, Runtime};

use super::file::FileWatch;
use crate::commands::DOCUMENT_CHANGED_EVENT;
use crate::state::{AppState, relock};
use crate::views::{DocumentChange, DocumentChanged};

#[derive(Default)]
pub struct DocumentWatchState(FileWatch);

/// Watch the file at `path` in place of whatever was watched; `None` stops watching. A folder
/// that cannot be watched leaves the focus check and Save's own check to notice.
pub fn follow<R: Runtime>(app: &AppHandle<R>, path: Option<&Path>) {
    let reporter = app.clone();
    app.state::<DocumentWatchState>().0.follow(path, move || {
        if let Some(changed) = check(&reporter) {
            let _ = reporter.emit(DOCUMENT_CHANGED_EVENT, changed);
        }
    });
}

/// How the open document's file stands on disk; `None` while it stands as opened or last
/// saved, and when nothing with a file is open.
pub fn check<R: Runtime>(app: &AppHandle<R>) -> Option<DocumentChanged> {
    let state = app.state::<AppState>();
    let guard = relock(&state.0);
    let session = guard.as_ref()?;
    let change = match session.disk_change() {
        DiskChange::Unchanged => return None,
        DiskChange::Changed => DocumentChange::Changed,
        DiskChange::Gone => DocumentChange::Gone,
    };
    Some(DocumentChanged {
        path: session.path()?.to_string_lossy().into_owned(),
        change,
        dirty: session.is_dirty(),
    })
}
