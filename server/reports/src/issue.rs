//! The background task that makes the missing issues.

use std::sync::Arc;

use reqwest::header::RETRY_AFTER;
use reqwest::{RequestBuilder, StatusCode};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::json;
use tokio::time::sleep;

use crate::App;
use crate::clock::{DAY, HOUR, stamp};
use crate::report::{Place, Report, is_hidden};
use crate::state::back_off;
use crate::store::{Folder, IssueState};

/// GitHub's limit is 65,536 characters.
const BODY_UNITS: usize = 64_000;
const TITLE_CHARS: usize = 80;
const ISSUES_PER_PAGE: usize = 30;
const MAX_PAGES: usize = 100;

/// Why there is no issue yet.
enum Trouble {
    /// Something about this one report. The others can go on.
    Report(String),
    /// GitHub, the network or the token, which would stop any report.
    GitHub {
        problem: String,
        retry_after: Option<u64>,
    },
}

pub async fn work(app: Arc<App>) {
    let mut failures = 0;
    let mut closed_until = 0;
    loop {
        if app.now() >= closed_until {
            match make_due_issues(&app, &mut failures).await {
                Ok(()) => {}
                Err(retry_after) => {
                    // GitHub never asks for more than an hour or so. The cap is for nonsense.
                    let wait = back_off(failures).max(retry_after.unwrap_or(0)).min(DAY);
                    eprintln!("trying GitHub again in {wait} seconds");
                    closed_until = app.now() + wait;
                    failures += 1;
                }
            }
        }
        tokio::select! {
            () = app.wake.notified() => {}
            () = sleep(app.config.tick) => {}
        }
    }
}

/// Goes on until nothing is due, or stops with the wait GitHub asked for, if it did.
async fn make_due_issues(app: &App, failures: &mut u32) -> Result<(), Option<u64>> {
    loop {
        // Outside the match, whose lock guard would live on into its arms.
        let due = app.state().next_due(app.now());
        let Some(folder) = due else { return Ok(()) };
        match make_issue(app, &folder).await {
            Ok(()) => {
                *failures = 0;
                app.state().issue_done(&folder);
            }
            Err(Trouble::Report(problem)) => {
                eprintln!("{}: no issue yet: {problem}", folder.number());
                app.state().issue_refused(&folder, app.now());
            }
            Err(Trouble::GitHub {
                problem,
                retry_after,
            }) => {
                eprintln!("{}: no issue yet: {problem}", folder.number());
                app.state().issue_failed(&folder);
                return Err(retry_after);
            }
        }
        sleep(app.config.issue_gap).await;
    }
}

/// Makes the report's issue once. `Sending` goes to the disk before the request does, and a report
/// found in that state is looked for on GitHub first, so an answer that was lost to a time-out, a
/// failure or a restart doesn't lead to a second issue.
///
/// One case remains: GitHub made the issue, the answer was lost, and the list doesn't show it at
/// the next try, because GitHub is behind or somebody has already deleted, moved or renamed it.
async fn make_issue(app: &App, folder: &Folder) -> Result<(), Trouble> {
    let store = &app.store;
    if !store.exists(folder) {
        return Ok(());
    }
    let on_disk = |error: std::io::Error| Trouble::Report(error.to_string());
    let report = store.report(folder).map_err(on_disk)?;
    let found = match store.issue_state(folder) {
        Some(IssueState::Made { .. }) => return Ok(()),
        Some(IssueState::Sending) => find(app, folder, &report).await?,
        None => None,
    };
    let issue = match found {
        Some(issue) => issue,
        None => {
            store
                .set_issue_state(folder, IssueState::Sending)
                .map_err(on_disk)?;
            create(app, folder, &report).await?
        }
    };
    store
        .set_issue_state(folder, IssueState::Made { issue })
        .map_err(on_disk)?;
    println!("{}: issue #{issue}", folder.number());
    Ok(())
}

#[derive(Deserialize)]
struct Created {
    number: u64,
}

#[derive(Deserialize)]
struct Listed {
    number: u64,
    title: String,
    created_at: String,
}

async fn create(app: &App, folder: &Folder, report: &Report) -> Result<u64, Trouble> {
    let request = app.http.post(issues_url(app)).json(&json!({
        "title": title(folder, report),
        "body": body(folder, report, &app.store.files(folder)),
    }));
    let created: Created = send(app, request, StatusCode::CREATED).await?;
    Ok(created.number)
}

/// Looks through the issues made since the report came, newest first.
async fn find(app: &App, folder: &Folder, report: &Report) -> Result<Option<u64>, Trouble> {
    // An hour's allowance for clocks that disagree. The stamps sort as text.
    let since = stamp(report.received.saturating_sub(HOUR));
    for page in 1..=MAX_PAGES {
        let url = format!(
            "{}?state=all&sort=created&direction=desc&per_page={ISSUES_PER_PAGE}&page={page}",
            issues_url(app)
        );
        let issues: Vec<Listed> = send(app, app.http.get(url), StatusCode::OK).await?;
        // Only the server writes the start of a title, so a player can't fake a match.
        let ours = |issue: &&Listed| issue.title.starts_with(folder.number());
        if let Some(issue) = issues.iter().find(ours) {
            return Ok(Some(issue.number));
        }
        let end = issues.len() < ISSUES_PER_PAGE
            || issues.last().is_none_or(|last| last.created_at < since);
        if end {
            return Ok(None);
        }
    }
    Err(Trouble::Report(
        "too many issues to look through".to_owned(),
    ))
}

fn issues_url(app: &App) -> String {
    let github = &app.config.github;
    format!("{}/repos/{}/issues", github.api, github.repo)
}

async fn send<T: DeserializeOwned>(
    app: &App,
    request: RequestBuilder,
    expected: StatusCode,
) -> Result<T, Trouble> {
    let network = |error: reqwest::Error| Trouble::GitHub {
        problem: error.without_url().to_string(),
        retry_after: None,
    };
    let response = request
        .bearer_auth(app.config.github.token.expose())
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .await
        .map_err(network)?;
    let status = response.status();
    if status == expected {
        return response.json().await.map_err(network);
    }
    let problem = format!("GitHub answered {status}");
    Err(match status {
        // GitHub read the request and didn't want this content.
        StatusCode::BAD_REQUEST
        | StatusCode::PAYLOAD_TOO_LARGE
        | StatusCode::UNPROCESSABLE_ENTITY => Trouble::Report(problem),
        // A 404 belongs here too: it is how GitHub says that a token can't see the repository.
        _ => Trouble::GitHub {
            problem,
            retry_after: response
                .headers()
                .get(RETRY_AFTER)
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.parse().ok()),
        },
    })
}

fn title(folder: &Folder, report: &Report) -> String {
    let what = visible(&report.what);
    let line = what
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .find(|line| !line.is_empty())
        .unwrap_or_default();
    let mut short: String = line.chars().take(TITLE_CHARS).collect();
    if short.len() < line.len() {
        short.push_str("...");
    }
    format!("{}: {short}", folder.number())
}

/// Every line outside a fence is the server's own, or a value from an alphabet without markup.
fn body(folder: &Folder, report: &Report, files: &[(String, u64)]) -> String {
    let place = match report.place {
        Place::App => "in Galaxy Forge",
        Place::Game => "in Stellaris",
    };
    let contact = match report.contact {
        Some(_) => "given, in report.json",
        None => "not given",
    };
    let mut body = format!(
        "- Where: {place}\n- App version: `{}`\n- Language: `{}`\n- Received: {}\n\
         - Folder: `{}`\n- Contact detail: {contact}\n",
        report.app_version,
        report.language,
        report.received_at,
        folder.name(),
    );
    if files.is_empty() {
        body.push_str("- Files: none\n");
    }
    for (name, bytes) in files {
        body.push_str(&format!("- File: `{name}`, {}\n", size(*bytes)));
    }

    let mut section = |heading: &str, text: &str| {
        body.push_str(&format!("\n### {heading}\n\n"));
        let room = BODY_UNITS.saturating_sub(units(&body));
        let (block, cut) = fenced(&visible(text), room);
        body.push_str(&block);
        if cut {
            body.push_str("\nCut here. The whole text is in report.json.\n");
        }
    };
    section("What went wrong", &report.what);
    if let Some(before) = &report.before {
        section("Just before", before);
    }
    section("Report", &report.report);
    body
}

/// `text` in a fence that no run of backticks in it can close, cut to fit `room`.
fn fenced(text: &str, room: usize) -> (String, bool) {
    let mut kept = text.trim_end();
    loop {
        let longest = kept.split(|c| c != '`').map(str::len).max().unwrap_or(0);
        let fence = "`".repeat(longest.max(2) + 1);
        let block = format!("{fence}text\n{kept}\n{fence}\n");
        let over = units(&block).saturating_sub(room);
        if over == 0 || kept.is_empty() {
            return (block, kept.len() < text.trim_end().len());
        }
        // A backtick can cost three units, itself and one in each fence.
        let chars = kept.chars().count().saturating_sub(over.div_ceil(3));
        kept = match kept.char_indices().nth(chars) {
            Some((at, _)) => &kept[..at],
            None => kept,
        };
    }
}

/// UTF-16 units, never fewer than the characters GitHub counts.
fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

fn visible(text: &str) -> String {
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .chars()
        .filter(|&c| c == '\n' || c == '\t' || !is_hidden(c))
        .collect()
}

fn size(bytes: u64) -> String {
    match bytes {
        0..1024 => format!("{bytes} bytes"),
        1024..1_048_576 => format!("{} KB", bytes.div_ceil(1024)),
        _ => format!("{:.1} MB", bytes as f64 / 1_048_576.0),
    }
}
