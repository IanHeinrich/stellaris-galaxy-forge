use std::collections::HashMap;
use std::ops::{Deref, DerefMut};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant};

use sgf_core::backup::{BackupCause, Unrecorded};
use sgf_core::document::SaveOutcome;
use sgf_core::paths;
use sgf_core::session::Session;
use sgf_core::views::HistoryView;
use sgf_gamedata::GameData;
use sgf_gamedata::scripts::{ScenarioBypasses, ScenarioOwners};
use sgf_gamedata::textures::Textures;
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_updater::Update;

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
/// the log, so no command that makes one has to.
pub struct Held<'a> {
    open: MutexGuard<'a, Open>,
    log: &'a Log,
    /// The history when the first edit began.
    before: Option<HistoryView>,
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
            open,
            log: app.state::<Log>().inner(),
            before: None,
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
        self.open.session = session;
        self.open.edit_crashed = false;
        self.open.first_backup = None;
    }

    /// The session has read its file again, so nothing of an edit is left in it.
    pub fn reread(&mut self) {
        self.before = None;
        self.open.edit_crashed = false;
        self.open.first_backup = None;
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
        let Some(before) = self.before.take() else {
            return;
        };
        if std::thread::panicking() {
            self.open.edit_crashed = true;
        } else if let Some(session) = &self.open.session {
            for line in steps(&before, &session.history()) {
                self.log.note(&line);
            }
        }
    }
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

/// The loaded install and mods; shared with blocking tasks, so behind an `Arc`.
/// `generation` counts every load, unload and accepted rebuild, and is the
/// version the app sees.
#[derive(Default)]
pub struct GameDataState {
    data: Mutex<Option<Arc<GameData>>>,
    generation: AtomicU64,
    /// Each scenario system's owner, kept until the game data or the scenario changes.
    pub owners: Cached<ScenarioOwners>,
    /// The bypasses the scripts place, on the same terms as the owners.
    pub bypasses: Cached<ScenarioBypasses>,
    /// The search labels, kept until the game data or a system's initializer or flags change.
    pub special_labels: Cached<SpecialLabels>,
}

/// Each special system's kinds, by the labels search matches them on.
pub type SpecialLabels = HashMap<u32, Vec<&'static str>>;

/// A whole-document pass last computed, with what it was computed from: the game-data
/// generation and a digest of the document's systems.
pub struct Cached<T>(Mutex<Option<Entry<T>>>);

struct Entry<T> {
    generation: u64,
    digest: u64,
    value: Arc<T>,
}

impl<T> Default for Cached<T> {
    fn default() -> Self {
        Self(Mutex::new(None))
    }
}

impl<T> Cached<T> {
    /// The pass as last computed from this `generation` and `digest`, else `compute`d and kept.
    /// The lock is not held while `compute` runs.
    pub fn get_or_compute(
        &self,
        generation: u64,
        digest: u64,
        compute: impl FnOnce() -> T,
    ) -> Arc<T> {
        if let Some(cached) = relock(&self.0)
            .as_ref()
            .filter(|cached| cached.generation == generation && cached.digest == digest)
        {
            return Arc::clone(&cached.value);
        }
        let value = Arc::new(compute());
        *relock(&self.0) = Some(Entry {
            generation,
            digest,
            value: Arc::clone(&value),
        });
        value
    }
}

impl GameDataState {
    /// A handle on the loaded game data that outlives the lock.
    pub fn loaded(&self) -> Option<Arc<GameData>> {
        self.lock().clone()
    }

    /// The loaded data and the generation it is, read together so a rebuild
    /// can tell whether anything replaced it meanwhile.
    pub fn snapshot(&self) -> Option<(u64, Arc<GameData>)> {
        let slot = self.lock();
        Some((self.generation(), slot.clone()?))
    }

    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::Relaxed)
    }

    /// Replace whatever is loaded, and return the new generation.
    pub fn store(&self, data: Option<Arc<GameData>>) -> u64 {
        let mut slot = self.lock();
        *slot = data;
        self.bump()
    }

    /// Take a rebuild, unless the data it started from has since been
    /// replaced or unloaded; then the new generation.
    pub fn swap(&self, from: u64, data: Arc<GameData>) -> Option<u64> {
        let mut slot = self.lock();
        if slot.is_none() || self.generation() != from {
            return None;
        }
        *slot = Some(data);
        Some(self.bump())
    }

    fn lock(&self) -> MutexGuard<'_, Option<Arc<GameData>>> {
        relock(&self.data)
    }

    fn bump(&self) -> u64 {
        self.generation.fetch_add(1, Ordering::Relaxed) + 1
    }
}

/// The records of what each save changed, kept in the file `run` names; until then none are.
/// Each one writes the whole file again, which can take over a second once it is full, so one
/// thread writes them behind the saves, in the order they landed.
#[derive(Default)]
pub struct BackupRecords(Mutex<Option<RecordWriter>>);

struct RecordWriter {
    file: PathBuf,
    queue: Sender<RecordJob>,
}

enum RecordJob {
    Write(Unrecorded),
    /// Answered once everything queued before it is written.
    Flush(Sender<()>),
}

impl BackupRecords {
    /// Keep the records in `file`.
    pub fn keep_in(&self, file: PathBuf) {
        let (queue, jobs) = mpsc::channel();
        let written = file.clone();
        std::thread::spawn(move || {
            for job in jobs {
                match job {
                    // The save has landed; without its record the backup lists all the same.
                    RecordJob::Write(record) => drop(record.write(&written)),
                    RecordJob::Flush(done) => drop(done.send(())),
                }
            }
        });
        *relock(&self.0) = Some(RecordWriter { file, queue });
    }

    /// Queue the record of `outcome`, which just landed.
    pub fn record(&self, outcome: &SaveOutcome) {
        if let Some(writer) = &*relock(&self.0)
            && let Ok(record) = Unrecorded::of(outcome)
        {
            let _ = writer.queue.send(RecordJob::Write(record));
        }
    }

    /// The records file, once every record queued so far is in it.
    pub fn flushed(&self) -> Option<PathBuf> {
        let (done, written) = mpsc::channel();
        let file = {
            let slot = relock(&self.0);
            let writer = slot.as_ref()?;
            let _ = writer.queue.send(RecordJob::Flush(done));
            writer.file.clone()
        };
        let _ = written.recv();
        Some(file)
    }
}

/// The on-disk PNG cache, created once for the app's lifetime.
pub struct TextureState(pub Textures);

/// An update a check found, with its bytes once they are downloaded and their signature checked.
#[derive(Clone)]
pub struct ParkedUpdate {
    pub update: Update,
    pub bytes: Option<Arc<[u8]>>,
}

/// The plugin's `Update` is the only thing that can install, and it does not cross
/// IPC, so it is parked here between the update commands.
#[derive(Default)]
pub struct UpdateState(Mutex<Option<ParkedUpdate>>);

impl UpdateState {
    /// Park what a check found. Bytes already downloaded stay only for the same release.
    pub fn put(&self, update: Option<Update>) {
        let mut parked = relock(&self.0);
        let old = parked.take();
        *parked = update.map(|update| ParkedUpdate {
            bytes: old
                .filter(|p| same_release(&p.update, &update))
                .and_then(|p| p.bytes),
            update,
        });
    }

    pub fn get(&self) -> Option<ParkedUpdate> {
        relock(&self.0).clone()
    }

    /// Keep the bytes downloaded for `update`, unless a check parked another release meanwhile.
    pub fn keep_bytes(&self, update: &Update, bytes: Vec<u8>) {
        if let Some(parked) = relock(&self.0).as_mut()
            && same_release(&parked.update, update)
        {
            parked.bytes = Some(bytes.into());
        }
    }
}

fn same_release(a: &Update, b: &Update) -> bool {
    a.version == b.version && a.signature == b.signature
}

/// [`relock`], or `None` when `mutex` is still held after `wait`.
pub(crate) fn relock_within<T>(mutex: &Mutex<T>, wait: Duration) -> Option<MutexGuard<'_, T>> {
    let deadline = Instant::now() + wait;
    loop {
        match mutex.try_lock() {
            Ok(guard) => return Some(guard),
            Err(TryLockError::Poisoned(e)) => return Some(e.into_inner()),
            Err(TryLockError::WouldBlock) if Instant::now() >= deadline => return None,
            Err(TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(10)),
        }
    }
}

/// `mutex` locked, taking it back from a holder that panicked: every value kept here stays
/// whole between statements.
pub(crate) fn relock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}
