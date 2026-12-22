//! The list of edits known to be broken (`compat/known-problems.json`): downloading it, keeping
//! the last good copy, and turning its edits off in the open session.
//!
//! One worker does every download, so two never overlap: once the player allows it, every hour,
//! and when the installed Stellaris version changes. The session lock is always taken before the
//! list's own, and neither is held over the network or the disk.

use std::future::Future;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime};

use sgf_core::ops::switches::{OpSwitches, Skipped};
use sgf_core::session::Session;
use sgf_gamedata::install::discovery::{LAUNCHER_SETTINGS, install_version};
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tokio::sync::Notify;
use tokio::time::timeout;

use crate::commands::KNOWN_PROBLEMS_CHANGED_EVENT;
use crate::log;
use crate::state::{GameDataState, held, relock};
use crate::watch::file::FileWatch;

const URL: &str = "https://raw.githubusercontent.com/IanHeinrich/stellaris-galaxy-forge/main/compat/known-problems.json";
const USER_AGENT: &str = "stellaris-galaxy-forge";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
/// How long the worker waits between two downloads when nothing wakes it.
const INTERVAL: Duration = Duration::from_secs(60 * 60);
/// The largest list taken, counted as it arrives.
const MAX_BYTES: usize = 256 * 1024;
/// The last good copy, in the app's data folder.
const COPY: &str = "known-problems.json";
/// In a debug build, the local file to read in place of the download.
const LOCAL_LIST: &str = "SGF_KNOWN_PROBLEMS";

pub type Pending<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// A download that did not work out. Being offline is normal, so nobody is told why.
#[derive(Debug)]
pub struct Failed;

/// Where the list is asked for.
pub trait Source: Send + Sync {
    fn request(&self) -> Pending<'_, Result<Reply, Failed>>;
}

pub struct Reply {
    pub status: u16,
    pub body: Box<dyn Body>,
}

pub trait Body: Send {
    /// The next piece, or `None` at the end.
    fn chunk(&mut self) -> Pending<'_, Result<Option<Vec<u8>>, Failed>>;
}

/// Where the list comes from, and where its last good copy is kept, if anywhere.
pub struct Origin {
    pub source: Box<dyn Source>,
    pub copy: Option<PathBuf>,
}

impl Origin {
    /// The download for a release build. A debug build never asks for it: it reads the file
    /// `SGF_KNOWN_PROBLEMS` names, else has no list.
    pub fn of_build<R: Runtime>(app: &AppHandle<R>) -> Option<Self> {
        if cfg!(debug_assertions) {
            let path = std::env::var_os(LOCAL_LIST).filter(|path| !path.is_empty())?;
            return Some(Self {
                source: Box::new(LocalFile(path.into())),
                copy: None,
            });
        }
        Some(Self {
            source: Box::new(Web),
            copy: app.path().app_data_dir().ok().map(|dir| dir.join(COPY)),
        })
    }
}

#[derive(Default)]
pub struct KnownProblemsState {
    /// Unset, nothing is ever asked for.
    origin: OnceLock<Origin>,
    known: Mutex<Known>,
    wake: Notify,
    launcher: FileWatch,
    /// The launcher settings as last read. Held over a read of the file, so rereads land in
    /// order; taken before the list's own lock.
    settings_read: Mutex<Option<Stamp>>,
}

impl KnownProblemsState {
    /// Read the list from `origin`, set once before the player's setting is known.
    pub fn read_from(&self, origin: Origin) {
        let _ = self.origin.set(origin);
    }
}

#[derive(Default)]
struct Known {
    allowed: bool,
    /// Counts the changes of `allowed`, so a list asked for before one is dropped after it.
    permission: u64,
    working: bool,
    list: Option<List>,
    /// The folder of the install the loaded game data came from.
    install: Option<PathBuf>,
    installed: Option<String>,
    /// The last version read from any install, which outlives an unload.
    seen: Option<String>,
    /// What the app was last told of.
    told: Option<InForce>,
}

#[derive(Clone)]
struct List {
    text: Arc<str>,
    switches: Arc<OpSwitches>,
}

/// A list and the installed version it is matched to.
type InForce = (Arc<str>, Option<String>);

impl List {
    fn read(text: String) -> Option<Self> {
        let switches = OpSwitches::parse(&text).ok()?;
        Some(Self {
            text: text.into(),
            switches: Arc::new(switches),
        })
    }
}

impl Known {
    fn in_force(&self) -> Option<InForce> {
        let list = self.list.as_ref()?;
        Some((Arc::clone(&list.text), self.installed.clone()))
    }

    /// Whether `version` is another than the last one seen.
    fn note_version(&mut self, version: String) -> bool {
        let newer = self.seen.as_ref().is_some_and(|seen| *seen != version);
        self.seen = Some(version.clone());
        self.installed = Some(version);
        newer
    }
}

/// Take the player's word on whether the list may be downloaded and used. Withdrawn, the list
/// goes, and so does one still on its way.
pub fn allow<R: Runtime>(app: &AppHandle<R>, allowed: bool) {
    let state = app.state::<KnownProblemsState>();
    let (permission, start) = {
        let mut known = relock(&state.known);
        if known.allowed == allowed {
            return;
        }
        known.allowed = allowed;
        known.permission += 1;
        known.list = None;
        let start = allowed && !known.working && state.origin.get().is_some();
        known.working |= start;
        (known.permission, start)
    };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let task = app.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || {
            if allowed {
                use_copy(&task, permission);
            }
            settle(&task);
        })
        .await;
        if !allowed {
            return;
        }
        look_again(&app);
        if start {
            work(app).await;
        }
    });
}

/// Have the worker do now what it does every hour: reread the installed version, then download
/// the list.
pub fn look_again<R: Runtime>(app: &AppHandle<R>) {
    app.state::<KnownProblemsState>().wake.notify_one();
}

/// Turn off in `session` the edits the list in use says are broken.
pub(crate) fn fit<R: Runtime>(app: &AppHandle<R>, session: &mut Session) {
    let (switches, installed) = {
        let state = app.state::<KnownProblemsState>();
        let known = relock(&state.known);
        let switches = known.list.as_ref().map(|list| Arc::clone(&list.switches));
        (switches.unwrap_or_default(), known.installed.clone())
    };
    let version = app.package_info().version.to_string();
    session.set_op_switches(switches, installed.as_deref(), &version);
}

/// Match the list to the version of the install the loaded game data came from, or to none, and
/// watch the file that holds the version.
pub(crate) fn follow_install<R: Runtime>(app: &AppHandle<R>) {
    let state = app.state::<KnownProblemsState>();
    let (install, newer) = {
        let mut known = relock(&state.known);
        // Read under the lock, so of two loads the last to get here takes the later one's.
        let loaded = app.state::<GameDataState>().loaded();
        let install = loaded.as_ref().map(|gd| gd.layout.install.clone());
        if install != known.install {
            known.installed = None;
        }
        known.install.clone_from(&install);
        let version = loaded.and_then(|gd| gd.version.clone());
        let newer = version.is_some_and(|version| known.note_version(version));
        (install, newer)
    };
    settle(app);
    let settings = install.map(|install| install.join(LAUNCHER_SETTINGS));
    let watcher = app.clone();
    state.launcher.follow(settings.as_deref(), move || {
        if reread_version(&watcher) {
            look_again(&watcher);
        }
    });
    if settings.is_none() {
        return;
    }
    // The file can have changed between the load reading it and the watch starting.
    *relock(&state.settings_read) = None;
    if reread_version(app) || newer {
        look_again(app);
    }
}

/// Read the installed version again if its file has changed, and match the list to it. Returns
/// whether it is another than before. A file Steam is still writing cannot be read, and leaves
/// the version as it was.
fn reread_version<R: Runtime>(app: &AppHandle<R>) -> bool {
    let state = app.state::<KnownProblemsState>();
    let newer = {
        let mut read = relock(&state.settings_read);
        let install = relock(&state.known).install.clone();
        let Some(install) = install else {
            return false;
        };
        if !changed_since(&mut read, &install.join(LAUNCHER_SETTINGS)) {
            return false;
        }
        let Some(version) = install_version(&install) else {
            return false;
        };
        let mut known = relock(&state.known);
        known.install.as_deref() == Some(install.as_path()) && known.note_version(version)
    };
    settle(app);
    newer
}

/// A file's length and modification time.
type Stamp = (u64, SystemTime);

/// Whether the file at `path` is there and is not as `read` has it, which is brought up to date.
/// On Linux the watcher reports a read of the file as a change, so a watcher that read it each
/// time would never stop.
fn changed_since(read: &mut Option<Stamp>, path: &Path) -> bool {
    let found = std::fs::metadata(path)
        .and_then(|meta| Ok((meta.len(), meta.modified()?)))
        .ok();
    let changed = found.is_some() && *read != found;
    *read = found;
    changed
}

/// Bring the open session up to what is in force, and tell the app when that is not what it was
/// last told of. The session lock is held until the two agree, so the app never hears of a change
/// before the session has it.
fn settle<R: Runtime>(app: &AppHandle<R>) {
    let changed = {
        let mut session = held(app);
        let state = app.state::<KnownProblemsState>();
        let changed = {
            let mut known = relock(&state.known);
            let in_force = known.in_force();
            let changed = known.told != in_force;
            known.told = in_force;
            changed
        };
        if let Some(session) = session.as_mut_without_edits() {
            fit(app, session);
        }
        changed
    };
    if changed {
        log::note(app, &summary(app));
        let _ = app.emit(KNOWN_PROBLEMS_CHANGED_EVENT, ());
    }
}

/// The list in use, for the log.
fn summary<R: Runtime>(app: &AppHandle<R>) -> String {
    let state = app.state::<KnownProblemsState>();
    let switches = match &relock(&state.known).list {
        Some(list) => Arc::clone(&list.switches),
        None => return "Known problems: no list".to_owned(),
    };
    let mut said = format!("Known problems: {} in the list", switches.count());
    for skipped in switches.skipped() {
        said += &match skipped {
            Skipped::Entry { index, reason } => format!(", skipped entry {index} ({reason})"),
            Skipped::Op { index, name } => format!(", skipped {name} of entry {index}"),
        };
    }
    format!("{said}; {}", in_force(app))
}

/// The titles of the known problems in force whatever document is open, by level.
pub(crate) fn in_force<R: Runtime>(app: &AppHandle<R>) -> String {
    let state = app.state::<KnownProblemsState>();
    let known = relock(&state.known);
    let Some(list) = &known.list else {
        return "no list".to_owned();
    };
    let version = app.package_info().version.to_string();
    let problems = list
        .switches
        .in_force_without_a_document(known.installed.as_deref(), &version);
    log::in_force(problems)
}

/// Use the copy on disk until a download answers.
fn use_copy<R: Runtime>(app: &AppHandle<R>, permission: u64) {
    let state = app.state::<KnownProblemsState>();
    let copy = state.origin.get().and_then(|origin| origin.copy.as_deref());
    let list = copy
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(List::read);
    let mut known = relock(&state.known);
    if known.permission == permission && known.list.is_none() {
        known.list = list;
    }
}

async fn work<R: Runtime>(app: AppHandle<R>) {
    let state = app.state::<KnownProblemsState>();
    let Some(origin) = state.origin.get() else {
        return;
    };
    loop {
        let _ = timeout(INTERVAL, state.wake.notified()).await;
        let task = app.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || reread_version(&task)).await;
        let permission = {
            let known = relock(&state.known);
            if !known.allowed {
                continue;
            }
            known.permission
        };
        let Ok(text) = download(origin.source.as_ref()).await else {
            continue;
        };
        let task = app.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || take(&task, permission, text)).await;
    }
}

/// Use and keep `text`, unless it is no list or `permission` has changed since it was asked for.
fn take<R: Runtime>(app: &AppHandle<R>, permission: u64, text: String) {
    let Some(list) = List::read(text) else {
        return;
    };
    let state = app.state::<KnownProblemsState>();
    {
        let mut known = relock(&state.known);
        if known.permission != permission {
            return;
        }
        known.list = Some(list.clone());
    }
    if let Some(copy) = state.origin.get().and_then(|origin| origin.copy.as_deref()) {
        // Without the copy, the next start waits for the download.
        let _ = keep(copy, &list.text);
    }
    settle(app);
}

fn keep(path: &Path, text: &str) -> std::io::Result<()> {
    let folder = path.parent().unwrap_or(Path::new(""));
    std::fs::create_dir_all(folder)?;
    let mut file = tempfile::NamedTempFile::new_in(folder)?;
    file.write_all(text.as_bytes())?;
    file.persist(path)?;
    Ok(())
}

async fn download(source: &dyn Source) -> Result<String, Failed> {
    let mut reply = source.request().await?;
    if reply.status != 200 {
        return Err(Failed);
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = reply.body.chunk().await? {
        if bytes.len() + chunk.len() > MAX_BYTES {
            return Err(Failed);
        }
        bytes.extend(chunk);
    }
    String::from_utf8(bytes).map_err(|_| Failed)
}

fn client() -> reqwest::Result<reqwest::Client> {
    // As the updater does: without a provider, building the client panics.
    if rustls::crypto::CryptoProvider::get_default().is_none() {
        let _ = rustls::crypto::ring::default_provider().install_default();
    }
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .https_only(true)
        .timeout(REQUEST_TIMEOUT)
        .build()
}

struct Web;

impl Source for Web {
    fn request(&self) -> Pending<'_, Result<Reply, Failed>> {
        Box::pin(async {
            let request = client().map_err(|_| Failed)?.get(URL).send();
            let response = request.await.map_err(|_| Failed)?;
            Ok(Reply {
                status: response.status().as_u16(),
                body: Box::new(response),
            })
        })
    }
}

impl Body for reqwest::Response {
    fn chunk(&mut self) -> Pending<'_, Result<Option<Vec<u8>>, Failed>> {
        Box::pin(async {
            let chunk = reqwest::Response::chunk(self).await.map_err(|_| Failed)?;
            Ok(chunk.map(|bytes| bytes.to_vec()))
        })
    }
}

struct LocalFile(PathBuf);

impl Source for LocalFile {
    fn request(&self) -> Pending<'_, Result<Reply, Failed>> {
        Box::pin(async {
            let bytes = std::fs::read(&self.0).map_err(|_| Failed)?;
            Ok(Reply {
                status: 200,
                body: Box::new(Whole(Some(bytes))),
            })
        })
    }
}

struct Whole(Option<Vec<u8>>);

impl Body for Whole {
    fn chunk(&mut self) -> Pending<'_, Result<Option<Vec<u8>>, Failed>> {
        Box::pin(async { Ok(self.0.take()) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_client_builds_and_refuses_plain_http() {
        let request = client().expect("a client").get("http://127.0.0.1:9/");
        let refused = tauri::async_runtime::block_on(request.send()).expect_err("plain http");
        assert!(refused.is_builder(), "{refused:?}");
    }

    #[test]
    fn a_file_is_read_again_only_once_it_changes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(LAUNCHER_SETTINGS);
        let mut read = None;
        assert!(!changed_since(&mut read, &path), "no file");

        std::fs::write(&path, "{}").unwrap();
        assert!(changed_since(&mut read, &path));
        std::fs::read(&path).unwrap();
        assert!(!changed_since(&mut read, &path), "only read");

        std::fs::write(&path, "{ }").unwrap();
        assert!(changed_since(&mut read, &path));
    }
}
