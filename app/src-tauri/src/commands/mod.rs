//! The Tauri commands. Names and argument names match the wrappers in `app/src/api/`, one
//! file per module here. The event names are written to `app/src/generated/shell.ts`.

pub mod add_body;
pub mod add_habitat;
pub mod add_megastructure;
pub mod add_ring_world;
pub mod add_system;
pub mod ambient_object;
pub mod backup;
pub mod bug_report;
pub mod editors;
pub mod entity;
pub mod gamedata;
pub mod listing;
pub mod megastructure;
pub mod megastructure_fits;
pub mod nebula;
pub mod paint;
pub mod pre_ftl;
pub mod precursor;
pub mod prepare;
pub mod scenario;
pub mod session;
pub mod update;

pub use add_body::*;
pub use add_habitat::*;
pub use add_megastructure::*;
pub use add_ring_world::*;
pub use add_system::*;
pub use ambient_object::*;
pub use backup::*;
pub use bug_report::*;
pub use editors::*;
pub use entity::*;
pub use gamedata::*;
pub use listing::*;
pub use megastructure::*;
pub use megastructure_fits::*;
pub use nebula::*;
pub use paint::*;
pub use pre_ftl::*;
pub use precursor::*;
pub use prepare::*;
pub use scenario::*;
pub use session::*;
pub use update::*;

use std::ops::Deref;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use sgf_core::message::{Message, MessageArg};
use sgf_core::ops::SystemRadii;
use sgf_core::session::Session;
use sgf_core::views::{Capabilities, ErrorKind, Progress, ProgressPhase, SgfError};
use sgf_gamedata::construction::ring_world::ring_world_types;
use sgf_gamedata::{GameData, LoadError};
use tauri::{AppHandle, Emitter, Manager, Runtime};

use crate::state::{Editing, GameDataState, Held, held};
use crate::{known_problems, log};

pub const PROGRESS_EVENT: &str = "sgf://progress";
pub const GAME_DATA_CHANGED_EVENT: &str = "sgf://gamedata-changed";
pub const DOCUMENT_CHANGED_EVENT: &str = "sgf://document-changed";
pub const KNOWN_PROBLEMS_CHANGED_EVENT: &str = "sgf://known-problems-changed";
pub const CRASHED_EVENT: &str = "sgf://crashed";
pub const BUG_REPORT_EVENT: &str = "sgf://bug-report";
pub const LINK_EVENT: &str = "sgf://link";

/// Progress fractions: `START` and `DONE` bracket every job, and an open validates from
/// `VALIDATE_AT`. A game data load reports its own fractions.
const START: f64 = 0.0;
const DONE: f64 = 1.0;
const VALIDATE_AT: f64 = 0.9;

/// Fit `session` to the loaded game data: systems sized by its defines, and stars and ring
/// worlds as the install names them, or vanilla's sizes and the key rules without any. The
/// edits known to be broken in its version are turned off.
pub(crate) fn fit_to_game_data<R: Runtime>(app: &AppHandle<R>, session: &mut Session) {
    let gd = app.state::<GameDataState>().loaded();
    session.set_radii(
        gd.as_ref()
            .map_or(SystemRadii::VANILLA, |gd| gd.system_radii),
    );
    session.set_star_classes(
        gd.as_ref()
            .map(|gd| gd.session_star_classes())
            .unwrap_or_default(),
    );
    session.set_names(gd.as_ref().map(|gd| gd.session_names()).unwrap_or_default());
    session.set_ring_world_types(gd.map(|gd| ring_world_types(&gd)).unwrap_or_default());
    known_problems::fit(app, session);
}

/// [`fit_to_game_data`] for the open session, once game data has loaded, unloaded or reloaded.
pub(crate) fn refit_open_session<R: Runtime>(app: &AppHandle<R>) {
    if let Some(session) = held(app).as_mut_without_edits() {
        fit_to_game_data(app, session);
    }
}

/// The loaded game data, or a refusal saying it is needed to `action`.
pub(crate) fn game_data<R: Runtime>(
    app: &AppHandle<R>,
    action: &'static str,
) -> Result<Arc<GameData>, SgfError> {
    app.state::<GameDataState>()
        .loaded()
        .ok_or_else(|| SgfError::no_game_data(Message::new(action)))
}

/// Run `f` over the open scenario and the loaded game data, off the caller's thread.
/// `None` without game data, on a document whose systems name no scripts, or when `f` finds
/// nothing; fails when nothing is open.
async fn with_scenario<R: Runtime, T: Send + 'static>(
    app: AppHandle<R>,
    f: impl FnOnce(&Session, &GameData, &GameDataState, u64) -> Option<T> + Send + 'static,
) -> Result<Option<T>, SgfError> {
    with_open(app.clone(), move |session| {
        let game_data = app.state::<GameDataState>();
        let Some((generation, gd)) = game_data.snapshot() else {
            return Ok(None);
        };
        if !Capabilities::of(session.doc()).scripted_owners {
            return Ok(None);
        }
        Ok(f(session, &gd, &game_data, generation))
    })
    .await
}

/// Run `f` on the blocking pool. A panic in it, which the log holds, answers the caller with the
/// one message for them all.
pub(crate) async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> T + Send + 'static,
) -> Result<T, SgfError> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|_| SgfError::new(ErrorKind::Io, Message::new("errors.app.crashed")))
}

/// Await `work`, and log `what` with how long it took and how it ended, by `outcome` when it
/// answers.
async fn timed<R: Runtime, T>(
    app: &AppHandle<R>,
    what: String,
    work: impl Future<Output = Result<T, SgfError>>,
    outcome: impl FnOnce(&T) -> &'static str,
) -> Result<T, SgfError> {
    let started = Instant::now();
    let result = work.await;
    let ended = match &result {
        Ok(answer) => outcome(answer).to_owned(),
        Err(e) => match reason(&e.message) {
            Some(why) => format!("failed: {e} ({why})"),
            None => format!("failed: {e}"),
        },
    };
    let took = started.elapsed().as_secs_f64();
    log::note(app, &format!("{what}, {took:.1} s: {ended}"));
    result
}

/// What a failure's message keeps back from the player and carries as its `detail`; `None` when
/// it says it already.
fn reason(message: &Message) -> Option<String> {
    let detail = match message.args.get("detail")? {
        MessageArg::Text(text) => text.clone(),
        MessageArg::Message(nested) => reason(nested).unwrap_or_else(|| nested.to_string()),
        MessageArg::Number(_) | MessageArg::List(_) => return None,
    };
    (!message.to_string().contains(&detail)).then_some(detail)
}

/// The name of the file at `path`, for the log.
fn file_name(path: impl AsRef<Path>) -> String {
    let name = path.as_ref().file_name();
    name.map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

/// Run `f` over the open session on the blocking pool, so neither the main thread nor an
/// async worker waits on the session lock. `f` holds the lock and may release it early.
async fn with_session<R: Runtime, T: Send + 'static>(
    app: AppHandle<R>,
    f: impl FnOnce(Held<'_>) -> Result<T, SgfError> + Send + 'static,
) -> Result<T, SgfError> {
    blocking(move || f(held(&app))).await?
}

/// [`with_session`] for a command that only reads the open session: `f` runs on it, and with
/// nothing open the answer is the `no_session` refusal.
async fn with_open<R: Runtime, T: Send + 'static>(
    app: AppHandle<R>,
    f: impl FnOnce(&Session) -> Result<T, SgfError> + Send + 'static,
) -> Result<T, SgfError> {
    with_session(app, move |guard| f(opened(&guard)?)).await
}

/// [`with_open`] for a command that changes the open session.
pub async fn with_open_mut<R: Runtime, T: Send + 'static>(
    app: AppHandle<R>,
    f: impl FnOnce(Editing<'_>) -> Result<T, SgfError> + Send + 'static,
) -> Result<T, SgfError> {
    with_session(app, move |mut guard| {
        f(guard.as_mut().ok_or_else(SgfError::no_session)?)
    })
    .await
}

/// [`with_open`] for a command that writes to the open session and makes no edit.
async fn with_open_without_edits<R: Runtime, T: Send + 'static>(
    app: AppHandle<R>,
    f: impl FnOnce(&mut Session) -> Result<T, SgfError> + Send + 'static,
) -> Result<T, SgfError> {
    with_session(app, move |mut guard| {
        f(guard
            .as_mut_without_edits()
            .ok_or_else(SgfError::no_session)?)
    })
    .await
}

/// The open session, for a command that lets the lock go before it is done with the document.
fn opened<'a>(guard: &'a Held<'_>) -> Result<&'a Session, SgfError> {
    guard.as_ref().ok_or_else(SgfError::no_session)
}

/// The open session when its document can do what `can` asks of its capabilities; else
/// `refusal`, as an `Op` error.
fn require<S: Deref<Target = Session>>(
    session: Option<S>,
    can: impl Fn(Capabilities) -> bool,
    refusal: &'static str,
) -> Result<S, SgfError> {
    let session = session.ok_or_else(SgfError::no_session)?;
    if !can(Capabilities::of(session.doc())) {
        return Err(SgfError::new(ErrorKind::Op, Message::new(refusal)));
    }
    Ok(session)
}

fn load_error(e: LoadError) -> SgfError {
    match e {
        LoadError::NoInstall { .. } => SgfError::new(ErrorKind::NoInstall, e.message()),
    }
}

fn io_error(e: impl ToString) -> SgfError {
    SgfError::detail(ErrorKind::Io, e.to_string())
}

fn progress<R: Runtime>(app: &AppHandle<R>, phase: ProgressPhase, fraction: f64) {
    let _ = app.emit(PROGRESS_EVENT, Progress { phase, fraction });
}
