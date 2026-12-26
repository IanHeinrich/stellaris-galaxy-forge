//! The open document behind its lock, and what is logged of the edits made while it is held.

use std::ops::{Deref, DerefMut};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use sgf_core::backup::BackupCause;
use sgf_core::document::SaveOutcome;
use sgf_core::paths;
use sgf_core::session::{Looked, Session};
use sgf_core::views::HistoryView;
use tauri::{AppHandle, Emitter, Manager, Runtime};

use super::{relock, relock_within};
use crate::events::DAMAGE_FOUND_EVENT;
use crate::log::Log;

/// The open document, which [`held`] gives.
#[derive(Default)]
pub struct AppState(Mutex<Open>);

#[derive(Default)]
struct Open {
    session: Option<Session>,
    /// A panic ended an edit of `session`, which may be half made.
    edit_crashed: bool,
    /// The backup the first save since `session` read its file left, `None` inside when that
    /// save left none that holds the file as it was read.
    first_backup: Option<Option<PathBuf>>,
}

/// The open document, locked. Letting it go writes the edits, undos and redos made meanwhile to
/// the log, and what was found to be damaged, so no command that makes one has to.
pub struct Held<'a> {
    open: MutexGuard<'a, Open>,
    log: &'a Log,
    /// The history when the first edit began.
    before: Option<HistoryView>,
    /// How much of the session had been looked through for damage that the app knows of.
    looked: Option<Looked>,
    /// Tells the app that more of the save is damaged than it knows of.
    damage_found: Box<dyn Fn() + 'a>,
}

/// The open document, once no one else holds it.
pub fn held<R: Runtime>(app: &AppHandle<R>) -> Held<'_> {
    Held::new(app, relock(&app.state::<AppState>().inner().0))
}

/// The open document, or `None` when someone else still holds it after `wait`.
pub fn held_within<R: Runtime>(app: &AppHandle<R>, wait: Duration) -> Option<Held<'_>> {
    let state = app.state::<AppState>().inner();
    Some(Held::new(app, relock_within(&state.0, wait)?))
}

impl<'a> Held<'a> {
    fn new<R: Runtime>(app: &'a AppHandle<R>, open: MutexGuard<'a, Open>) -> Self {
        Self {
            looked: open.session.as_ref().map(Session::looked),
            open,
            log: app.state::<Log>().inner(),
            before: None,
            damage_found: Box::new(|| {
                let _ = app.emit(DAMAGE_FOUND_EVENT, ());
            }),
        }
    }

    pub fn as_ref(&self) -> Option<&Session> {
        self.open.session.as_ref()
    }

    /// The session, to read it and then edit it.
    pub fn as_mut(&mut self) -> Option<Editing<'_>> {
        Some(Editing {
            session: self.open.session.as_mut()?,
            before: &mut self.before,
        })
    }

    /// The session, for work that writes to it and makes no edit: a save, or what the shell
    /// sets. A panic in it leaves the edits whole.
    pub fn as_mut_without_edits(&mut self) -> Option<&mut Session> {
        self.open.session.as_mut()
    }

    /// Make `session` the open document, or leave none open.
    pub fn replace(&mut self, session: Option<Session>) {
        self.before = None;
        self.looked = None;
        self.open.session = session;
        self.open.edit_crashed = false;
        self.open.first_backup = None;
    }

    /// The session has read its file again, so nothing of an edit is left in it.
    pub fn reread(&mut self) {
        self.before = None;
        self.looked = None;
        self.open.edit_crashed = false;
        self.open.first_backup = None;
    }

    /// What is known to be damaged so far is in what the command answers with.
    pub fn damage_told(&mut self) {
        self.looked = self.open.session.as_ref().map(Session::looked);
    }

    /// The session has been saved with `outcome`.
    pub fn saved(&mut self, outcome: &SaveOutcome) {
        if !outcome.written {
            return;
        }
        self.open
            .first_backup
            .get_or_insert_with(|| match outcome.cause {
                BackupCause::Edits => outcome.backup.clone(),
                // Over another file, or over what another program wrote meanwhile.
                _ => None,
            });
    }

    /// The backup with the document's file as it was before the edits made since it was opened;
    /// `None` until they are saved over it.
    pub fn before_edits(&self) -> Option<&Path> {
        self.open.first_backup.as_ref()?.as_deref()
    }

    /// The backup at `from` is now at `to`.
    pub fn backup_renamed(&mut self, from: &Path, to: &Path) {
        if let Some(Some(backup)) = &mut self.open.first_backup
            && paths::same_file(backup, from)
        {
            *backup = to.to_path_buf();
        }
    }

    /// Whether an edit of the open document crashed, so it may be half made.
    pub fn edit_crashed(&self) -> bool {
        self.open.edit_crashed
    }
}

/// The session, on its way to an edit. The edit begins where it is first used as `&mut`: a panic
/// from there on may leave it half made, and one in the reading before may not.
pub struct Editing<'a> {
    session: &'a mut Session,
    before: &'a mut Option<HistoryView>,
}

impl Deref for Editing<'_> {
    type Target = Session;

    fn deref(&self) -> &Session {
        self.session
    }
}

impl DerefMut for Editing<'_> {
    fn deref_mut(&mut self) -> &mut Session {
        self.before.get_or_insert_with(|| self.session.history());
        self.session
    }
}

impl Drop for Held<'_> {
    fn drop(&mut self) {
        let before = self.before.take();
        if std::thread::panicking() {
            self.open.edit_crashed |= before.is_some();
            return;
        }
        let Some(session) = &self.open.session else {
            return;
        };
        for line in before.map_or_else(Vec::new, |before| steps(&before, &session.history())) {
            self.log.note(&line);
        }
        let looked = self.looked.as_ref();
        let found = looked.map_or_else(Vec::new, |looked| session.damaged_since(looked));
        if !found.is_empty() {
            self.log.note(&damaged_line(&found));
            (self.damage_found)();
        }
    }
}

/// What the log says of the parts of a save that are `damaged`.
pub(crate) fn damaged_line(damaged: &[String]) -> String {
    format!("Damaged save: {}", damaged.join("; "))
}

/// What took a session's history from `before` to `after`, a line each.
fn steps(before: &HistoryView, after: &HistoryView) -> Vec<String> {
    let (undone, done) = (after.redo.first(), after.undo.last());
    if after.undo.len() < before.undo.len() && after.redo.len() > before.redo.len() {
        return undone
            .map(|entry| format!("Undo: {}", entry.description))
            .into_iter()
            .collect();
    }
    let redone = after.redo.len() + 1 == before.redo.len() && before.redo.first() == done;
    let verb = if redone { "Redo" } else { "Edit" };
    let made = after.undo.iter().skip(before.undo.len());
    made.map(|entry| format!("{verb}: {}", entry.description))
        .collect()
}
