//! One module per `sgf` subcommand, and the little they share.

pub mod add_body;
pub mod add_megastructure;
pub mod add_system;
pub mod apply;
pub mod backups;
pub mod check;
pub mod copy_planet;
pub mod details;
pub mod export;
pub mod gamedata;
pub mod inspect;
pub mod links;
pub mod mutate;
pub mod pre_ftl;
pub mod prepare;
pub mod roundtrip;
pub mod saved_system;
pub mod shape;
pub mod special;
pub mod special_layouts;
pub mod synth;
pub mod texture;
pub mod validate;

use std::path::Path;
use std::process::ExitCode;

use sgf_core::document;
use sgf_core::session::{Session, SessionError};
use sgf_core::validate::{Issue, Severity};
use sgf_gamedata::{GameData, LoadError, LoadOptions};

/// What every command returns; an error is printed by `main` and exits 1.
pub type Run = Result<Outcome, Box<dyn std::error::Error>>;

/// A command's verdict. `Failed` is an answer, not an error: an unknown system, a
/// validator error, a roundtrip that differs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Ok,
    Failed,
    /// `check` has no verdict: a file could not be read as a save.
    Unreadable,
}

impl From<Outcome> for ExitCode {
    fn from(outcome: Outcome) -> Self {
        match outcome {
            Outcome::Ok => Self::SUCCESS,
            Outcome::Failed => Self::FAILURE,
            Outcome::Unreadable => Self::from(2),
        }
    }
}

/// The install's definitions and localisation, with no progress reporting.
pub fn game_data(opts: &LoadOptions) -> Result<GameData, LoadError> {
    sgf_gamedata::load(opts, sgf_gamedata::Meter::silent())
}

/// [`game_data`], or `None` once a warning has said what is done `without` it.
pub fn game_data_or_warn(opts: &LoadOptions, without: &str) -> Option<GameData> {
    game_data(opts)
        .inspect_err(|e| eprintln!("warning: {e}; {without}"))
        .ok()
}

/// The install `--install` names, an error when it can't be read, else the one found, or `None`
/// once a warning has said what is done `without` it.
pub fn named_or_found(opts: &LoadOptions, without: &str) -> Result<Option<GameData>, LoadError> {
    match &opts.install {
        Some(_) => game_data(opts).map(Some),
        None => Ok(game_data_or_warn(opts, without)),
    }
}

/// The save or scenario at `path`, fitted to `gd` as the app fits the document it has open.
pub fn open_fitted(path: &Path, gd: &GameData) -> Result<Session, SessionError> {
    let mut session = Session::open(path)?;
    GameData::fit(Some(gd), &mut session);
    Ok(session)
}

/// A save-only command's refusal, printed and returned when `path` holds anything but a save.
pub fn saves_only(command: &str, path: &Path) -> Option<Outcome> {
    (path.is_file() && !document::is_save_file(path)).then(|| {
        println!(
            "{command}: {} is not a save; this command reads saves only",
            path.display()
        );
        Outcome::Failed
    })
}

/// Print every issue and the summary line; returns the number of errors.
pub fn print_issues(issues: &[Issue]) -> usize {
    for issue in issues {
        println!("{}", issue_line(issue));
    }
    println!("validate: {}", tally(issues));
    errors(issues)
}

pub fn issue_line(issue: &Issue) -> String {
    let detail = issue
        .detail()
        .map_or_else(String::new, |detail| format!(" ({detail})"));
    let said = &issue.message;
    format!("{} {}: {said}{detail}", issue.severity, issue.code)
}

pub fn errors(issues: &[Issue]) -> usize {
    count(issues, Severity::Error)
}

/// How many issues there are of each severity.
pub fn tally(issues: &[Issue]) -> String {
    format!(
        "{} warning(s), {} error(s), {} note(s)",
        count(issues, Severity::Warning),
        errors(issues),
        count(issues, Severity::Info)
    )
}

fn count(issues: &[Issue], severity: Severity) -> usize {
    issues.iter().filter(|i| i.severity == severity).count()
}

pub fn join<T: ToString>(items: impl IntoIterator<Item = T>) -> String {
    items
        .into_iter()
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}
