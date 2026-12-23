//! What the player sends when something went wrong: the web view's side of the log, the report
//! they copy, and the places they send it. Nothing here sends anything.

use std::time::Duration;

use sgf_core::views::SgfError;
use sgf_gamedata::install::discovery::find_install;
use tauri::{AppHandle, Manager, Runtime, State, Url};

use super::update::ISSUES_URL;
use super::{blocking, file_name, io_error, with_session};
use crate::known_problems;
use crate::log::{self, Log};
use crate::state::{GameDataState, held_within};

/// The longest report, in characters, and the most of it that each part may take. All at their
/// most, they leave room for a crash of this run.
const MAX_REPORT: usize = 10_000;
const MAX_MODS: usize = 2_500;
const MAX_LINE: usize = 350;
const MAX_CRASHED_RUN: usize = 2_600;
/// The most of one log entry a report quotes: a crash has its trace.
const MAX_QUOTE: usize = 500;
const MAX_CRASH_QUOTE: usize = 2_000;
/// The most of an error in the web view, which can hold a whole component's trace.
const MAX_APP_ERROR: usize = 4_000;
/// How long the report waits for the open document, which a command that hangs never lets go.
const DOCUMENT_WAIT: Duration = Duration::from_secs(2);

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
         Paste the report from Help > Report a problem here, and attach the two newest log files.\n\n\n\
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
pub async fn problem_report<R: Runtime>(
    app: AppHandle<R>,
    language: String,
) -> Result<String, SgfError> {
    blocking(move || compose(&app, &language)).await
}

fn compose<R: Runtime>(app: &AppHandle<R>, language: &str) -> String {
    let log = app.state::<Log>();
    let gd = app.state::<GameDataState>().loaded();
    let mut facts = vec![log::app_version(app), log::system()];
    match &gd {
        Some(gd) => {
            let mods = log::mods(gd);
            facts.push(format!("{}, install found", log::game_version(gd)));
            facts.push(format!(
                "Language: {language}, game data in {}",
                gd.loc.language
            ));
            facts.push(format!("Mods {}", listed(&mods)));
        }
        None => {
            let install = match find_install(None) {
                Ok(_) => "install found",
                Err(_) => "no install found",
            };
            facts.push(format!("Stellaris: {install}, game data not loaded"));
            facts.push(format!("Language: {language}"));
        }
    }
    let (document, problems, unfamiliar) = open_document_facts(app);
    facts.push(format!("Document: {document}"));
    if !unfamiliar.is_empty() {
        facts.push(format!("Not recognised in it: {unfamiliar}"));
    }
    facts.push(format!("Known problems: {problems}"));

    let mut report = String::new();
    for fact in facts {
        let max = if fact.starts_with("Mods (") {
            MAX_MODS + 50
        } else {
            MAX_LINE
        };
        report += &format!("- {}\n", log.clean(&fact, max));
    }
    let crashed = quoted(&log.crashed_run(), MAX_CRASHED_RUN);
    if !crashed.is_empty() {
        report += &format!("\nEnd of the log of the last run, which crashed:\n\n{crashed}");
    }
    report += "\nThe last log entries:\n\n";
    let left = MAX_REPORT.saturating_sub(report.chars().count());
    report + &quoted(&log.recent(), left)
}

/// The open document, the known problems in force for it and what of it the editor doesn't know.
fn open_document_facts<R: Runtime>(app: &AppHandle<R>) -> (String, String, String) {
    let Some(held) = held_within(app, DOCUMENT_WAIT) else {
        return (
            "busy".to_owned(),
            known_problems::in_force(app),
            String::new(),
        );
    };
    let Some(session) = held.as_ref() else {
        drop(held);
        return (
            "none open".to_owned(),
            known_problems::in_force(app),
            String::new(),
        );
    };
    let kind = session.kind();
    let name = session
        .path()
        .map_or_else(|| "no file yet".to_owned(), file_name);
    let edits = match session.is_dirty() {
        true => "unsaved edits",
        false => "no unsaved edits",
    };
    let crashed = match held.edit_crashed() {
        true => ", an edit crashed",
        false => "",
    };
    let problems = session.known_problems();
    let problems = problems.iter().map(|p| (p.level, p.title.as_str()));
    (
        format!("{kind}, {name}, {edits}{crashed}"),
        log::in_force(problems),
        session.unfamiliar().join("; "),
    )
}

/// `mods` with their number, as many as fit.
fn listed(mods: &[String]) -> String {
    let mut said = format!("({})", mods.len());
    let mut length = 0;
    for (i, name) in mods.iter().enumerate() {
        length += name.chars().count() + 2;
        if length > MAX_MODS {
            said += &format!(" and {} more", mods.len() - i);
            break;
        }
        said += if i == 0 { ": " } else { ", " };
        said += name;
    }
    said
}

/// The last crash of `entries` and the newest others that fit in `max` characters with it, in the
/// order they came, each line indented by four spaces.
fn quoted(entries: &[String], max: usize) -> String {
    let crash = entries.iter().rposition(|entry| log::is_crash(entry));
    let newest = (0..entries.len()).rev().filter(|&i| Some(i) != crash);
    let mut left = max;
    let mut kept = Vec::new();
    for i in crash.into_iter().chain(newest) {
        let entry = quote(&entries[i]);
        let length = entry.chars().count();
        if length > left {
            break;
        }
        left -= length;
        kept.push((i, entry));
    }
    kept.sort_by_key(|(i, _)| *i);
    kept.into_iter().map(|(_, entry)| entry).collect()
}

/// `entry` indented, and cut to the most a report quotes of one.
fn quote(entry: &str) -> String {
    let most = match log::is_crash(entry) {
        true => MAX_CRASH_QUOTE,
        false => MAX_QUOTE,
    };
    let lines: Vec<String> = entry.lines().map(|line| format!("    {line}")).collect();
    let mut quote = lines.join("\n");
    if let Some((cut, _)) = quote.char_indices().nth(most) {
        quote.truncate(cut);
        quote.push('…');
    }
    quote + "\n"
}
