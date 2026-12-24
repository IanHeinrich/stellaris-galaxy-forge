//! Whether a save is written in a shape the editor doesn't know, as one from a game update that
//! renamed or moved something would be. An edit to such a save may miss what it should change,
//! so the player is told. Nothing is refused over it.
//!
//! Two signs count: links that disagree in numbers no save the game wrote has shown, and a key
//! the editor reads that no entry of a table has, of those [`KEY_PATHS`] says every save of its
//! version has. The second is for what no link shows, such as the lanes and the star class of a
//! system.

use std::ops::Range;

use crate::document::Document;
use crate::format::save;
use crate::keys;
use crate::keys::paths::{KEY_PATHS, Version};
use crate::scan::{self, Entity, Index, Value};

use super::{Issue, Severity};

/// How many links may disagree in a save the game wrote. The newest saves of 156 campaigns,
/// 3.4 to 4.6 and 58 of them with mods, had three at most, while a renamed key broke hundreds.
const DISAGREEING_LINKS: usize = 25;

/// How many live entries a table needs before a key that none of them has says anything.
const ENOUGH_ENTRIES: usize = 20;

/// What stands between a table and a key of its entries in a key path.
const ENTRY: &str = "/#/";

/// What of the save `doc` was opened from is in a shape the editor doesn't know, a line each for
/// the log; none for a save it knows. `links` is what [`super::references::check`] found in it,
/// or why it could not be read.
pub(crate) fn unfamiliar(doc: &Document, links: Result<&[Issue], String>) -> Vec<String> {
    let (src, index) = (doc.original(), doc.index());
    let mut lines = Vec::new();
    match links {
        Err(reason) => lines.push(format!("the links could not be read: {reason}")),
        Ok(links) => {
            let mut disagree = links.iter().filter(|link| link.severity != Severity::Info);
            let count = disagree.clone().count();
            if count > DISAGREEING_LINKS
                && let Some(first) = disagree.next()
            {
                lines.push(format!(
                    "{count} links disagree, the first: {}",
                    first.message
                ));
            }
        }
    }
    let version = version(src, index).or_else(|| numbers(&save::version(doc)));
    if version.is_none() {
        lines.push("the version could not be read".to_owned());
    }
    let expected = || {
        let always = KEY_PATHS.iter().filter(|row| row.always_in(version));
        always.map(|row| row.path)
    };
    for table in expected().filter(|path| !path.contains(ENTRY)) {
        let keys = expected()
            .filter_map(|path| path.split_once(ENTRY))
            .filter(|(within, _)| *within == table)
            .map(|(_, key)| key)
            .collect();
        lines.extend(missing(src, index, table, keys));
    }
    lines
}

/// The version the `gamestate` names, by which the paths it should have are chosen.
fn version(src: &[u8], index: &Index) -> Option<Version> {
    let Value::Scalar(text) = index.section(keys::meta::VERSION)?.value else {
        return None;
    };
    let text = std::str::from_utf8(scan::unquote(text.slice(src))).ok()?;
    numbers(text)
}

fn numbers(version: &str) -> Option<Version> {
    let mut numbers = save::version_numbers(version);
    Some((numbers.next()?, numbers.next()?))
}

/// Which of `keys` no entry of `table` has, or that the table itself is missing.
fn missing(
    src: &[u8],
    index: &Index,
    table: &'static str,
    mut keys: Vec<&'static str>,
) -> Vec<String> {
    let name = table.replace('/', ".");
    let mut scanned: Option<Index> = None;
    let mut inner = table;
    while let Some((section, rest)) = inner.split_once('/') {
        let block = scanned.as_ref().unwrap_or(index).section(section);
        scanned = block.and_then(|section| match section.value {
            Value::Block { open, close } => scan::scan_range(src, open + 1..close).ok(),
            Value::Scalar(_) => None,
        });
        if scanned.is_none() {
            return vec![format!("no {name}")];
        }
        inner = rest;
    }
    let within = scanned.as_ref().unwrap_or(index);
    if within.section(inner).is_none() {
        return vec![format!("no {name}")];
    }
    let entries: &[Entity] = within.entities(inner);
    let live = || {
        entries.iter().filter_map(|entity| match entity.value {
            Value::Block { open, close } => Some(open + 1..close),
            Value::Scalar(_) => None,
        })
    };
    if live().take(ENOUGH_ENTRIES).count() < ENOUGH_ENTRIES {
        return Vec::new();
    }
    for entry in live() {
        keys.retain(|path| !has(src, entry.clone(), path));
        if keys.is_empty() {
            break;
        }
    }
    keys.iter()
        .map(|key| format!("no {name} has {}", key.replace('/', ".")))
        .collect()
}

/// Whether the statements in `range` hold the key at `path`.
fn has(src: &[u8], range: Range<usize>, path: &str) -> bool {
    let Ok(index) = scan::scan_range(src, range) else {
        return false;
    };
    let (key, rest) = path
        .split_once('/')
        .map_or((path, None), |(key, rest)| (key, Some(rest)));
    index.sections_named(key).any(|section| match rest {
        None => true,
        Some(rest) => match section.value {
            Value::Block { open, close } => has(src, open + 1..close, rest),
            Value::Scalar(_) => false,
        },
    })
}
