//! The report the player reads and sends: the facts of this copy of the app and what is open in it,
//! and the end of the log.

use sgf_gamedata::install::discovery::find_install;
use tauri::{AppHandle, Manager, Runtime};

use super::DOCUMENT_WAIT;
use crate::commands::file_name;
use crate::known_problems;
use crate::log::{self, Log};
use crate::state::document::held_within;
use crate::state::game_data::GameDataState;

/// The longest report, in characters, and the most of it that each part may take. All at their
/// most, they leave room for a crash of this run.
const MAX_REPORT: usize = 10_000;
const MAX_MODS: usize = 2_500;
const MAX_LINE: usize = 350;
const MAX_CRASHED_RUN: usize = 2_600;
/// The most of one log entry a report quotes: a crash has its trace.
const MAX_QUOTE: usize = 500;
const MAX_CRASH_QUOTE: usize = 2_000;

/// The report the player copies, as `commands::bug_report` answers it.
pub(crate) fn compose<R: Runtime>(app: &AppHandle<R>, language: &str) -> String {
    let log = app.state::<Log>();
    let gd = app.state::<GameDataState>().loaded();
    // Each with the most of it that is kept, in characters.
    let mut facts = vec![(log::app_version(app), MAX_LINE), (log::system(), MAX_LINE)];
    match &gd {
        Some(gd) => {
            let mods = log::mods(gd);
            facts.push((
                format!("{}, install found", log::game_version(gd)),
                MAX_LINE,
            ));
            facts.push((
                format!("Language: {language}, game data in {}", gd.loc.language),
                MAX_LINE,
            ));
            facts.push((format!("Mods {}", listed(&mods)), MAX_MODS + 50));
        }
        None => {
            let install = match find_install(None) {
                Ok(_) => "install found",
                Err(_) => "no install found",
            };
            facts.push((
                format!("Stellaris: {install}, game data not loaded"),
                MAX_LINE,
            ));
            facts.push((format!("Language: {language}"), MAX_LINE));
        }
    }
    let (document, problems, [unfamiliar, damaged]) = open_document_facts(app);
    facts.push((format!("Document: {document}"), MAX_LINE));
    if !unfamiliar.is_empty() {
        facts.push((format!("Not recognised in it: {unfamiliar}"), MAX_LINE));
    }
    if !damaged.is_empty() {
        facts.push((format!("Damaged in it: {damaged}"), MAX_LINE));
    }
    facts.push((format!("Known problems: {problems}"), MAX_LINE));

    let mut report = String::new();
    for (fact, max) in facts {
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

/// The open document, the known problems in force for it, and what of it the editor doesn't know and
/// what is damaged.
fn open_document_facts<R: Runtime>(app: &AppHandle<R>) -> (String, String, [String; 2]) {
    let Some(held) = held_within(app, DOCUMENT_WAIT) else {
        return (
            "busy".to_owned(),
            known_problems::in_force(app),
            Default::default(),
        );
    };
    let Some(session) = held.as_ref() else {
        drop(held);
        return (
            "none open".to_owned(),
            known_problems::in_force(app),
            Default::default(),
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
        [session.unfamiliar(), session.damaged()].map(|lines| lines.join("; ")),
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
