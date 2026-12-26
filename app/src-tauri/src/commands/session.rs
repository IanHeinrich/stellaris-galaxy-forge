//! The one open document: opening it, editing it, and writing it back.

use std::path::Path;
use std::sync::Arc;

use sgf_core::document;
use sgf_core::export::{self, ExportReport, ScenarioProfile};
use sgf_core::format::save::details::ModelUse;
use sgf_core::library;
use sgf_core::message::Message;
use sgf_core::ops::Op;
use sgf_core::session::{SaveConsent, Session, SessionError};
use sgf_core::validate::{Issue, IssueCode};
use sgf_core::views::{
    Capabilities, DocumentKind, EditResult, ErrorKind, ExportResult, GalaxyView, KnownProblems,
    OpenResult, ProgressPhase, SaveReply, SaveResult, SgfError, TurnedOffEdit,
};
use sgf_gamedata::GameData;
use tauri::{AppHandle, Manager, Runtime};

use super::{
    DONE, START, VALIDATE_AT, applied, blocking, file_name, fit_to_game_data, io_error, opened,
    progress, require, timed, with_open, with_open_mut, with_session,
};
use crate::log;
use crate::state::backups::BackupRecords;
use crate::state::document::damaged_line;
use crate::state::game_data::GameDataState;
use crate::views::DocumentChanged;
use crate::watch::document as watched;

const NO_EXPORT: &str = "errors.app.no_export";

/// Open `path`, a save or a scenario script, as the session, replacing any open one.
/// Emits `sgf://progress`.
#[tauri::command]
pub async fn open_document<R: Runtime>(
    app: AppHandle<R>,
    path: String,
) -> Result<OpenResult, SgfError> {
    let what = format!("Open {}", file_name(&path));
    install(app, what, any_session, move |_| {
        Ok((Session::open(path)?, Vec::new()))
    })
    .await
}

/// Read the open document's file again as the session. Unless `discard`, refuses with an `Op`
/// error while the document holds unsaved edits, so an edit made after the change on disk was
/// seen is never lost. Emits `sgf://progress`.
#[tauri::command]
pub async fn reload_document<R: Runtime>(
    app: AppHandle<R>,
    discard: bool,
) -> Result<OpenResult, SgfError> {
    let path = with_open(app.clone(), move |session| {
        if !discard {
            keep_unsaved_edits(Some(session))?;
        }
        session
            .path()
            .map(Path::to_path_buf)
            .ok_or_else(|| SgfError::new(ErrorKind::Op, Message::new("errors.app.no_file")))
    })
    .await?;
    let replaces = if discard {
        any_session
    } else {
        keep_unsaved_edits
    };
    let what = format!("Reload {}", file_name(&path));
    install(app, what, replaces, move |_| {
        Ok((Session::open(path)?, Vec::new()))
    })
    .await
}

/// How the open document's file stands on disk, as the watcher reports it; `None` while it
/// stands as opened or last saved, and when nothing with a file is open.
#[tauri::command]
pub async fn check_document_on_disk<R: Runtime>(
    app: AppHandle<R>,
) -> Result<Option<DocumentChanged>, SgfError> {
    blocking(move || watched::check(&app)).await
}

pub(super) fn any_session(_: Option<&Session>) -> Result<(), SgfError> {
    Ok(())
}

fn keep_unsaved_edits(session: Option<&Session>) -> Result<(), SgfError> {
    match session {
        Some(session) if session.is_dirty() => Err(SgfError::new(
            ErrorKind::Op,
            Message::new("errors.app.unsaved_changes"),
        )),
        _ => Ok(()),
    }
}

/// Open the save at `path` as a new, unsaved scenario holding its galaxy; the save is
/// untouched, and the issues are the scenario's own, with a note per kind of bypass the
/// scenario could not carry over. `profile` is plain when absent. Emits `sgf://progress`.
#[tauri::command]
pub async fn open_as_scenario<R: Runtime>(
    app: AppHandle<R>,
    path: String,
    profile: Option<ScenarioProfile>,
) -> Result<OpenResult, SgfError> {
    let what = format!("Open {} as a scenario", file_name(&path));
    install(app, what, any_session, move |gd| {
        let (resolve, sources) = sgf_gamedata::export_resolvers(gd.as_deref());
        let profile = profile.unwrap_or_default();
        let (session, report) =
            export::open_save_as_scenario(Path::new(&path), &resolve, &sources, profile)?;
        let dropped = report
            .issues(profile)
            .into_iter()
            .filter(|issue| issue.code == IssueCode::ExportDropped)
            .collect();
        Ok((session, dropped))
    })
    .await
}

/// Which kind of document the file at `path` holds, read from its first bytes. Fails when
/// the file cannot be read or is too short to tell, so the caller goes by its name.
#[tauri::command]
pub async fn document_kind(path: String) -> Result<DocumentKind, SgfError> {
    blocking(move || {
        let length = std::fs::metadata(&path).map_err(io_error)?.len();
        if length < SNIFFED_BYTES {
            return Err(io_error(format!("{path} is too short to tell its kind")));
        }
        Ok(document::sniff(&path))
    })
    .await?
}

/// Start an empty, unsaved scenario called `name`; `radius` sizes the map's canvas
/// until systems give it an extent of its own, `core_radius` is written to the header.
/// `profile` is plain when absent. Emits `sgf://progress`.
#[tauri::command]
pub async fn new_scenario<R: Runtime>(
    app: AppHandle<R>,
    name: String,
    radius: f64,
    core_radius: f64,
    profile: Option<ScenarioProfile>,
) -> Result<OpenResult, SgfError> {
    install(app, "New scenario".to_owned(), any_session, move |_| {
        let profile = profile.unwrap_or_default();
        let session = export::new_scenario(&name, radius, core_radius, profile)?;
        Ok((session, Vec::new()))
    })
    .await
}

/// Write the open save's galaxy as a scenario script at `path`, backing up any file
/// there; the session stays as it is. `profile` is plain when absent. Emits
/// `sgf://progress`.
#[tauri::command]
pub async fn export_scenario<R: Runtime>(
    app: AppHandle<R>,
    path: String,
    profile: Option<ScenarioProfile>,
) -> Result<ExportResult, SgfError> {
    progress(&app, ProgressPhase::Write, START);
    let gd = app.state::<GameDataState>().loaded();
    let (text, report, dirty) = with_session(app.clone(), {
        let path = path.clone();
        move |guard| {
            let session = require(guard.as_ref(), |c| c.export, NO_EXPORT)?;
            let (resolve, sources) = sgf_gamedata::export_resolvers(gd.as_deref());
            let name = Path::new(&path)
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| session.title());
            let (text, report) = export::scenario_text(
                session.graph(),
                &export::options_for_session(session, &name),
                &resolve,
                &sources,
                profile.unwrap_or_default(),
            );
            Ok((text, report, session.is_dirty()))
        }
    })
    .await?;
    let task_app = app.clone();
    let outcome = blocking(move || {
        let outcome = export::write_scenario(Path::new(&path), &text)?;
        task_app.state::<BackupRecords>().record(&outcome);
        Ok::<_, SgfError>(outcome)
    })
    .await??;
    let save = SaveResult {
        path: outcome.path.to_string_lossy().into_owned(),
        cloud: library::is_cloud_save(&outcome.path),
        backup_path: outcome.backup.map(|p| p.to_string_lossy().into_owned()),
        dirty,
    };
    progress(&app, ProgressPhase::Done, DONE);
    Ok(ExportResult { save, report })
}

/// What exporting the open save under `profile` would report, without writing anything.
/// `profile` is plain when absent.
#[tauri::command]
pub async fn preview_export<R: Runtime>(
    app: AppHandle<R>,
    profile: Option<ScenarioProfile>,
) -> Result<ExportReport, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    with_session(app, move |guard| {
        let session = require(guard.as_ref(), |c| c.export, NO_EXPORT)?;
        let (resolve, sources) = sgf_gamedata::export_resolvers(gd.as_deref());
        let (_, report) = export::scenario_text(
            session.graph(),
            &export::options_for_session(session, &session.title()),
            &resolve,
            &sources,
            profile.unwrap_or_default(),
        );
        Ok(report)
    })
    .await
}

/// Build a session off the main thread, report it and make it the open one, unless `replaces`
/// refuses the session open by then. The build returns the session and any issues of its own to
/// list after the session's. The log calls it `what`.
pub(super) async fn install<R: Runtime>(
    app: AppHandle<R>,
    what: String,
    replaces: fn(Option<&Session>) -> Result<(), SgfError>,
    build: impl FnOnce(Option<Arc<GameData>>) -> Result<(Session, Vec<Issue>), SgfError>
    + Send
    + 'static,
) -> Result<OpenResult, SgfError> {
    let work = open_built(app.clone(), replaces, build);
    timed(&app, what, work, |_| "done").await
}

async fn open_built<R: Runtime>(
    app: AppHandle<R>,
    replaces: fn(Option<&Session>) -> Result<(), SgfError>,
    build: impl FnOnce(Option<Arc<GameData>>) -> Result<(Session, Vec<Issue>), SgfError>
    + Send
    + 'static,
) -> Result<OpenResult, SgfError> {
    progress(&app, ProgressPhase::Read, START);
    let gd = app.state::<GameDataState>().loaded();
    let task_app = app.clone();
    let (session, result) = blocking(move || {
        let (mut session, extra) = build(gd)?;
        // The first fit is what validation sees. Game data can load or reload while this runs,
        // so the second, under the lock, fits the session to whatever is loaded when it lands.
        fit_to_game_data(&task_app, &mut session);
        progress(&task_app, ProgressPhase::Validate, VALIDATE_AT);
        let mut result = session.open_result()?;
        result.issues.extend(extra);
        Ok::<_, SgfError>((session, result))
    })
    .await??;
    let fitting = app.clone();
    with_session(app.clone(), move |mut guard| {
        replaces(guard.as_ref())?;
        let mut session = session;
        fit_to_game_data(&fitting, &mut session);
        guard.replace(Some(session));
        Ok(())
    })
    .await?;
    watched::follow(&app, result.path.as_deref().map(Path::new));
    progress(&app, ProgressPhase::Done, DONE);
    Ok(result)
}

/// The open document's galaxy as it stands, for the map to read again once game data
/// changes the star each system is drawn as.
#[tauri::command]
pub async fn get_galaxy<R: Runtime>(app: AppHandle<R>) -> Result<GalaxyView, SgfError> {
    with_open(app, |session| Ok(GalaxyView::from(session.graph()))).await
}

/// The open document's issues as they stand, for the list to read again once game data
/// changes the names they give.
#[tauri::command]
pub async fn get_issues<R: Runtime>(app: AppHandle<R>) -> Result<Vec<Issue>, SgfError> {
    with_open(app, |session| Ok(session.validate())).await
}

/// The bytes [`document::sniff`] reads to tell a save from a scenario.
const SNIFFED_BYTES: u64 = 4;

/// Builds the details projection so search also finds planets and fleets, and returns the
/// issues with the findings that read the details; idempotent.
#[tauri::command]
pub async fn warm_details<R: Runtime>(app: AppHandle<R>) -> Result<Vec<Issue>, SgfError> {
    with_session(app, |mut guard| {
        let session = (guard.as_mut_without_edits()).ok_or_else(SgfError::no_session)?;
        let issues = session.warm_details().map_err(SessionError::from)?;
        guard.damage_told();
        Ok(issues)
    })
    .await
}

/// Whether the open save has parts in a shape the editor doesn't know. Which ones goes in the
/// log, for a bug report, and so do the parts that are damaged, with why each can't be read.
#[tauri::command]
pub async fn save_is_unfamiliar<R: Runtime>(app: AppHandle<R>) -> Result<bool, SgfError> {
    let read = |session: &Session| Ok((session.unfamiliar(), session.damaged()));
    let (found, damaged) = with_open(app.clone(), read).await?;
    if !damaged.is_empty() {
        log::note(&app, &damaged_line(&damaged));
    }
    if !found.is_empty() {
        log::note(&app, &format!("Unfamiliar save: {}", found.join("; ")));
    }
    Ok(!found.is_empty())
}

/// Every megastructure row, starbase and planet of the open save, with what picks the model
/// each is drawn from, so the app can bake those models before a system is opened; none for
/// a scenario.
#[tauri::command]
pub async fn get_model_uses<R: Runtime>(app: AppHandle<R>) -> Result<Vec<ModelUse>, SgfError> {
    with_open(app, |session| {
        if !Capabilities::of(session.doc()).details {
            return Ok(Vec::new());
        }
        Ok(session.details().map_err(SessionError::from)?.models())
    })
    .await
}

/// Apply `op` to the open document, with what it needs from the loaded game data filled in as
/// `GameData::complete` fills it.
#[tauri::command]
pub async fn apply_op<R: Runtime>(app: AppHandle<R>, op: Op) -> Result<EditResult, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    with_open_mut(app, move |mut session| {
        let op = GameData::complete(gd.as_deref(), &session, op)?;
        applied(&mut session, op)
    })
    .await
}

/// Why `op` would be refused, or `None` when it would apply. The session is left as it was.
#[tauri::command]
pub async fn check_op<R: Runtime>(app: AppHandle<R>, op: Op) -> Result<Option<Message>, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    with_open(app, move |session| {
        let op = GameData::complete(gd.as_deref(), session, op)?;
        Ok(session.check_op(&op))
    })
    .await
}

/// What the history would say of `op` once applied, or the refusal as an `op` error; the session
/// is left as it was.
#[tauri::command]
pub async fn describe_op<R: Runtime>(app: AppHandle<R>, op: Op) -> Result<Message, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    with_open(app, move |session| {
        let op = GameData::complete(gd.as_deref(), session, op)?;
        session
            .describe_op(&op)
            .map_err(|refusal| SgfError::new(ErrorKind::Op, refusal))
    })
    .await
}

/// The edits known to be broken for the open document.
#[tauri::command]
pub async fn known_problems<R: Runtime>(app: AppHandle<R>) -> Result<KnownProblems, SgfError> {
    with_open(app, |session| {
        Ok(KnownProblems {
            problems: session.known_problems(),
            unchecked_game: session.unchecked_game(),
        })
    })
    .await
}

/// The edits not saved yet that are turned off now.
#[tauri::command]
pub async fn turned_off_edits<R: Runtime>(
    app: AppHandle<R>,
) -> Result<Vec<TurnedOffEdit>, SgfError> {
    with_open(app, |session| Ok(session.turned_off_edits())).await
}

#[tauri::command]
pub async fn undo<R: Runtime>(app: AppHandle<R>) -> Result<Option<EditResult>, SgfError> {
    with_open_mut(app, |mut session| {
        let result = session.undo()?;
        Ok(result.map(|r| session.edit_result(r)))
    })
    .await
}

#[tauri::command]
pub async fn redo<R: Runtime>(app: AppHandle<R>) -> Result<Option<EditResult>, SgfError> {
    with_open_mut(app, |mut session| {
        let result = session.redo()?;
        Ok(result.map(|r| session.edit_result(r)))
    })
    .await
}

/// Write the open session in place, backing up any file already there. Refuses with
/// `changed_on_disk` when something else wrote the file since it was opened or last saved,
/// unless `force`. Answers with the links the edits broke, writing nothing, when one can break
/// the game, or when none can and `accept_mismatches` is not set. Room for the new backup is made
/// without the one at `spare`, which is about to be opened. Emits `sgf://progress`.
#[tauri::command]
pub async fn save<R: Runtime>(
    app: AppHandle<R>,
    force: bool,
    accept_mismatches: bool,
    spare: Option<String>,
) -> Result<SaveReply, SgfError> {
    let consent = SaveConsent {
        force,
        mismatches: accept_mismatches,
    };
    save_to(app, None, spare, consent).await
}

/// Write the open session to `path`, which becomes the session's path. When `path` is the
/// session's own file it refuses and takes `force` as `save` does, and links the edits broke
/// hold it back as they do `save`, and `spare` is left as `save` leaves it. Emits `sgf://progress`.
#[tauri::command]
pub async fn save_as<R: Runtime>(
    app: AppHandle<R>,
    path: String,
    force: bool,
    accept_mismatches: bool,
    spare: Option<String>,
) -> Result<SaveReply, SgfError> {
    let consent = SaveConsent {
        force,
        mismatches: accept_mismatches,
    };
    save_to(app, Some(path), spare, consent).await
}

/// Write a copy of the open session to `path`, whatever links its edits broke. The session
/// keeps its own file, which `path` may not be, and its unsaved edits. Emits `sgf://progress`.
#[tauri::command]
pub async fn save_copy<R: Runtime>(
    app: AppHandle<R>,
    path: String,
) -> Result<SaveResult, SgfError> {
    progress(&app, ProgressPhase::Write, START);
    let task_app = app.clone();
    let what = format!("Save a copy as {}", file_name(&path));
    let work = with_open(app.clone(), move |session| {
        let report = |fraction| progress(&task_app, ProgressPhase::Write, fraction);
        let outcome = session.save_copy_with(&path, report)?;
        task_app.state::<BackupRecords>().record(&outcome);
        Ok(session.save_result(outcome))
    });
    let result = timed(&app, what, work, |_| "done").await?;
    progress(&app, ProgressPhase::Done, DONE);
    Ok(result)
}

/// The process id of the running Stellaris, which can save over the file being saved; `None`
/// when the game is not running. Fails when the process list can't be read.
#[tauri::command(async)]
pub fn stellaris_pid() -> Result<Option<u32>, SgfError> {
    crate::game::running_pid().map_err(io_error)
}

async fn save_to<R: Runtime>(
    app: AppHandle<R>,
    path: Option<String>,
    spare: Option<String>,
    consent: SaveConsent,
) -> Result<SaveReply, SgfError> {
    progress(&app, ProgressPhase::Write, START);
    let what = match &path {
        Some(path) => format!("Save as {}", file_name(path)),
        None => {
            let own = with_open(app.clone(), |session| Ok(session.path().map(file_name))).await?;
            let own = own.unwrap_or_else(|| "a document with no file".to_owned());
            format!("Save {own}")
        }
    };
    let task_app = app.clone();
    let work = with_session(app.clone(), move |mut guard| {
        let report = |fraction| progress(&task_app, ProgressPhase::Write, fraction);
        let saved = guard
            .as_mut_without_edits()
            .ok_or_else(SgfError::no_session)?
            .save_sparing(
                path.as_deref().map(Path::new),
                spare.as_deref().map(Path::new),
                consent,
                report,
            );
        if let Ok(outcome) = &saved {
            task_app.state::<BackupRecords>().record(outcome);
            guard.saved(outcome);
        }
        opened(&guard)?.save_reply(saved)
    });
    let reply = timed(&app, what, work, save_outcome).await?;
    if let SaveReply::Saved(result) = &reply {
        watched::follow(&app, Some(Path::new(&result.path)));
        progress(&app, ProgressPhase::Done, DONE);
    }
    Ok(reply)
}

fn save_outcome(reply: &SaveReply) -> &'static str {
    match reply {
        SaveReply::Saved(_) => "done",
        _ => "held back, the edits left links broken",
    }
}

#[tauri::command]
pub async fn close_document<R: Runtime>(app: AppHandle<R>) -> Result<(), SgfError> {
    with_session(app.clone(), |mut guard| {
        guard.replace(None);
        Ok(())
    })
    .await?;
    watched::follow(&app, None);
    Ok(())
}
