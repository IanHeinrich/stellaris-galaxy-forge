//! What the player sends when something went wrong: the web view's side of the log, the report,
//! the form that sends it, the link that opens the form, and the places they can post it
//! themselves.

use std::path::PathBuf;

use sgf_core::views::SgfError;
use tauri::{AppHandle, Manager, Runtime, State, Url};

use super::listing::listed_user_dir;
use super::{blocking, io_error, with_session};
use crate::bug_report::report::compose;
use crate::bug_report::{self, BugReportState};
use crate::link::{self, Link};
use crate::links::ISSUES_URL;
use crate::log::{self, Log};
use crate::state::game_data::GameDataState;
use crate::views::{BugReportFile, BugReportForm, BugReportOutcome};

/// The most of an error in the web view, which can hold a whole component's trace.
const MAX_APP_ERROR: usize = 4_000;

/// Log that `command` answered the app with `error`.
#[tauri::command(async)]
pub fn log_failure(log: State<'_, Log>, command: String, error: SgfError) {
    let key = &error.message.key;
    log.note(&format!(
        "{command} failed, {:?}, {key}: {error}",
        error.kind
    ));
}

/// Log `text`, an error nothing in the web view caught.
#[tauri::command(async)]
pub fn log_app_error(log: State<'_, Log>, text: String) {
    log.note_cut(&format!("App error: {text}"), MAX_APP_ERROR);
}

/// Whether the last run ended in a crash: true once.
#[tauri::command]
pub fn crashed_last_time(log: State<'_, Log>) -> bool {
    log.take_crashed()
}

/// Whether an edit of the open document crashed, so the document may hold half of it. It waits
/// for a command that is crashing now.
#[tauri::command]
pub async fn edit_crashed<R: Runtime>(app: AppHandle<R>) -> Result<bool, SgfError> {
    with_session(app, |held| Ok(held.edit_crashed())).await
}

/// Show the folder of the logs.
#[tauri::command]
pub async fn open_log_folder<R: Runtime>(app: AppHandle<R>) -> Result<(), SgfError> {
    let folder = match app.state::<Log>().folder() {
        Some(folder) => folder.to_path_buf(),
        None => app.path().app_log_dir().map_err(io_error)?,
    };
    blocking(move || {
        std::fs::create_dir_all(&folder).map_err(io_error)?;
        tauri_plugin_opener::open_path(&folder, None::<&str>).map_err(io_error)
    })
    .await?
}

/// Start a new issue on GitHub in the user's browser.
#[tauri::command]
pub fn open_new_issue<R: Runtime>(app: AppHandle<R>) -> Result<(), SgfError> {
    tauri_plugin_opener::open_url(new_issue_url(&app), None::<&str>).map_err(io_error)
}

/// The address of a new issue with its headings and the two versions filled in, and nothing of
/// the player's.
pub fn new_issue_url<R: Runtime>(app: &AppHandle<R>) -> String {
    let gd = app.state::<GameDataState>().loaded();
    let game = gd.map_or_else(
        || "Stellaris version: ".to_owned(),
        |gd| log::game_version(&gd),
    );
    let body = format!(
        "### What happened\n\n\n\
         ### What you did before it\n\n\n\
         ### Report\n\n\
         Paste the report from Help > Report a bug here, and attach the two newest log files.\n\n\n\
         ### Versions\n\n{}\n{game}\n",
        log::app_version(app)
    );
    let mut url = Url::parse(ISSUES_URL)
        .and_then(|issues| issues.join("new"))
        .expect("the issues page is a URL");
    url.query_pairs_mut()
        .append_pair("title", "")
        .append_pair("body", &body);
    url.into()
}

/// The report the player copies: the versions, what is open and loaded, and the end of the log,
/// after that of the last run when it crashed. The log is indented as Markdown wants it, so it
/// keeps its lines on Reddit too.
#[tauri::command]
pub async fn bug_report<R: Runtime>(
    app: AppHandle<R>,
    language: String,
) -> Result<String, SgfError> {
    blocking(move || compose(&app, &language)).await
}

/// The files the player can send with the report, Stellaris's `error.log` among them. The user
/// folder it is in is the one `save_dirs` finds.
#[tauri::command]
pub async fn bug_report_files<R: Runtime>(
    app: AppHandle<R>,
    install_path: Option<String>,
    user_dir: Option<String>,
) -> Result<Vec<BugReportFile>, SgfError> {
    blocking(move || {
        let game_log = game_log(&app, install_path, user_dir);
        bug_report::list_files(&app, game_log)
    })
    .await
}

/// Send the bug report in `form` and wait for how it ended, emitting `sgf://bug-report` as it
/// goes. A report still on its way is cancelled.
#[tauri::command]
pub async fn send_bug_report<R: Runtime>(
    app: AppHandle<R>,
    form: BugReportForm,
    install_path: Option<String>,
    user_dir: Option<String>,
) -> Result<BugReportOutcome, SgfError> {
    bug_report::send(&app, form, |app| game_log(app, install_path, user_dir)).await
}

/// Stop the bug report on its way. `send_bug_report` answers with what the server has.
#[tauri::command]
pub fn cancel_bug_report(state: State<'_, BugReportState>) {
    state.cancel();
}

/// Whether a `galaxyforge://` link asks for the bug report form: true once for each. The window
/// comes to the front for any link.
#[tauri::command(async)]
pub fn take_link<R: Runtime>(app: AppHandle<R>) -> bool {
    link::take(&app) == Some(Link::ReportABug)
}

/// Where Stellaris writes what went wrong in it.
fn game_log<R: Runtime>(
    app: &AppHandle<R>,
    install_path: Option<String>,
    user_dir: Option<String>,
) -> Option<PathBuf> {
    let user_dir = listed_user_dir(app, install_path, user_dir)?;
    Some(user_dir.join("logs").join("error.log"))
}
