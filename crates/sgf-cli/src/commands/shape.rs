//! `sgf shape`: every key path of a save with its count, with `--diff` the paths a save adds
//! to and drops from others, or with `--dates` the numbers that read as a date; a difference
//! is information, never a failure.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use sgf_core::date::GameDate;
use sgf_core::lexer::{TokenKind, tokens};
use sgf_core::shape::{self, ShapeDiff};
use sgf_core::{archive, scan};

use super::{Outcome, Run, saves_only};

type Paths = BTreeMap<String, usize>;

pub fn run(sav: &Path, others: &[PathBuf], sections: &[String], dates: bool) -> Run {
    for path in std::iter::once(sav).chain(others.iter().map(PathBuf::as_path)) {
        if let Some(outcome) = saves_only("shape", path) {
            return Ok(outcome);
        }
    }
    if dates {
        print_dates(&archive::read_sav(sav)?.gamestate, sections)?;
        return Ok(Outcome::Ok);
    }
    let paths = key_paths(sav, sections)?;
    if others.is_empty() {
        print_paths(&paths);
    } else {
        print_diff(&diff(&paths, others, sections)?);
    }
    Ok(Outcome::Ok)
}

/// The paths of `new` that none of `others` has, and those all of them have that `new` lacks,
/// each without what stands under a path already listed.
fn diff(
    new: &Paths,
    others: &[PathBuf],
    sections: &[String],
) -> Result<ShapeDiff, Box<dyn std::error::Error>> {
    let mut any = Paths::new();
    let mut every: Option<Paths> = None;
    for other in others {
        let paths = key_paths(other, sections)?;
        match &mut every {
            Some(every) => every.retain(|path, _| paths.contains_key(path)),
            None => every = Some(paths.clone()),
        }
        any.extend(paths);
    }
    Ok(ShapeDiff {
        added: highest(shape::diff(&any, new).added),
        removed: highest(shape::diff(&every.unwrap_or_default(), new).removed),
    })
}

/// `paths` without those under another of them.
fn highest(paths: Vec<String>) -> Vec<String> {
    let all: BTreeSet<&str> = paths.iter().map(String::as_str).collect();
    let under = |path: &str| {
        path.match_indices('/')
            .any(|(at, _)| all.contains(&path[..at]))
    };
    paths.iter().filter(|path| !under(path)).cloned().collect()
}

/// The save's key paths, kept to `sections` when any are named.
fn key_paths(sav: &Path, sections: &[String]) -> Result<Paths, Box<dyn std::error::Error>> {
    let gamestate = archive::read_sav(sav)?.gamestate;
    let mut paths = shape::key_paths(&gamestate)?;
    if !sections.is_empty() {
        paths.retain(|path, _| sections.iter().any(|s| s == shape::section_of(path)));
    }
    Ok(paths)
}

fn print_paths(paths: &Paths) {
    let mut section = None;
    for (path, count) in paths {
        let this = shape::section_of(path);
        if section.is_some_and(|s| s != this) {
            println!();
        }
        section = Some(this);
        println!("{count:>9} {path}");
    }
}

fn print_diff(diff: &ShapeDiff) {
    let mut sections: Vec<&str> = diff
        .removed
        .iter()
        .chain(&diff.added)
        .map(|p| shape::section_of(p))
        .collect();
    sections.sort_unstable();
    sections.dedup();
    for section in &sections {
        println!("{section}");
        for path in diff
            .removed
            .iter()
            .filter(|p| shape::section_of(p) == *section)
        {
            println!("- {path}");
        }
        for path in diff
            .added
            .iter()
            .filter(|p| shape::section_of(p) == *section)
        {
            println!("+ {path}");
        }
        println!();
    }
    match sections.len() {
        1 => println!("1 section differs"),
        n => println!("{n} sections differ"),
    }
}

/// Blocks whose keys are names the game or a mod made up.
const FREE_FORM: [&str; 3] = ["flags", "variables", "ship_names"];

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Dated {
    /// Whether `SetDate` moves it: an hour count under `flags` but for `flag_days`, or the day
    /// count `unformable_since`.
    moved: bool,
    unit: &'static str,
}

/// Every number of `gamestate` from the first day of the game to its date, counted in days or
/// in hours, by key path.
fn print_dates(gamestate: &[u8], sections: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let index = scan::scan(gamestate)?;
    let today: GameDate = match index.section("date").map(|date| date.value) {
        Some(scan::Value::Scalar(text)) => {
            std::str::from_utf8(scan::unquote(text.slice(gamestate)))?.parse()?
        }
        _ => return Err("the save has no date".into()),
    };
    let days = GameDate::START.days()..=today.days();
    let hours = GameDate::START.hours()..=today.hours() + 23;

    let mut found: BTreeMap<(Dated, String), usize> = BTreeMap::new();
    for section in index.sections() {
        let name = scan::key_name(gamestate, section);
        if !sections.is_empty() && !sections.iter().any(|s| s.as_str() == name.as_ref()) {
            continue;
        }
        each_value(section.stmt.slice(gamestate), |path, value| {
            let Some(number) = std::str::from_utf8(value)
                .ok()
                .and_then(|text| text.parse::<i64>().ok())
            else {
                return;
            };
            let unit = if days.contains(&number) {
                "days"
            } else if hours.contains(&number) {
                "hours"
            } else {
                return;
            };
            let key = path.last().map_or("", String::as_str);
            let in_flags = path.iter().rev().skip(1).any(|part| part == "flags");
            let moved = match unit {
                "hours" => in_flags && key != "flag_days",
                _ => key == "unformable_since",
            };
            *found
                .entry((Dated { moved, unit }, path.join("/")))
                .or_default() += 1;
        });
    }

    println!(
        "numbers that read as a day or an hour from {} to {today}",
        GameDate::START
    );
    if today == GameDate::START {
        println!(
            "the save is on the first day of the game, so only that day is looked for: a later \
             save says more"
        );
    }
    for (moved, heading) in [(false, "not moved by SetDate"), (true, "moved by SetDate")] {
        println!("{heading}:");
        let mut listed = found
            .iter()
            .filter(|((dated, _), _)| dated.moved == moved)
            .peekable();
        if listed.peek().is_none() {
            println!("  none");
        }
        for ((dated, path), count) in listed {
            println!("{count:>9} {:<5} {path}", dated.unit);
        }
    }
    Ok(())
}

/// Call `value` for every unquoted value of one top-level statement, with its key path. An id
/// is `#`, a block without a key `[]` and a made-up name `*`; a list's items have their
/// block's path.
fn each_value(statement: &[u8], mut value: impl FnMut(&[String], &[u8])) {
    let mut path: Vec<String> = Vec::new();
    let mut key: Option<String> = None;
    let mut scalar: Option<(&[u8], bool)> = None;
    for token in tokens(statement, 0) {
        let text = token.span.slice(statement);
        if token.kind != TokenKind::Eq
            && let Some((item, false)) = scalar.take()
        {
            value(&path, item);
        }
        match token.kind {
            TokenKind::Scalar { quoted } => match key.take() {
                Some(name) => {
                    if !quoted {
                        path.push(name);
                        value(&path, text);
                        path.pop();
                    }
                }
                None => scalar = Some((text, quoted)),
            },
            TokenKind::Eq | TokenKind::Cmp(_) => {
                let Some((name, _)) = scalar.take() else {
                    continue;
                };
                let name = scan::unquote(name);
                let free = path
                    .last()
                    .is_some_and(|block| FREE_FORM.contains(&block.as_str()));
                key = Some(if free {
                    "*".to_owned()
                } else if !name.is_empty() && name.iter().all(u8::is_ascii_digit) {
                    "#".to_owned()
                } else {
                    String::from_utf8_lossy(name).into_owned()
                });
            }
            TokenKind::LBrace => path.push(key.take().unwrap_or_else(|| "[]".to_owned())),
            TokenKind::RBrace => {
                path.pop();
            }
        }
    }
    if let Some((item, false)) = scalar {
        value(&path, item);
    }
}
