//! What a save turned out to hold that can't be read and that neither the galaxy nor the details
//! show: an edit came upon it, or the scan went past it.

use std::borrow::Cow;

use super::{Issue, issue, row, section};
use crate::Span;
use crate::cst;
use crate::document::Document;
use crate::format::save::added::row_anchor;
use crate::keys;
use crate::message::{Message, MessageArg};
use crate::overlay::Anchor;
use crate::projections::galaxy::GalaxyGraph;
use crate::scan::key_name;
use crate::validate::links::Table;

const WHOLE: &str = "validation.entry_skipped.whole";

/// The issues of all that is known to be unreadable now and that no issue of `listed` names, from
/// what has been read so far.
pub(crate) fn found(doc: &Document, g: &GalaxyGraph, listed: &[Issue]) -> Vec<Issue> {
    let mut issues: Vec<Issue> = Vec::new();
    let mut list = |found: Issue| {
        if !listed
            .iter()
            .chain(&issues)
            .any(|known| at(known) == at(&found))
        {
            issues.push(found);
        }
    };
    for (key, reason) in sections(doc) {
        list(issue(WHOLE, section(&key), key.into_owned(), reason));
    }
    for table in Table::all() {
        let Some(Ok(rows)) = doc.loaded().found_in(doc, table) else {
            continue;
        };
        // Both tables of `construction` number their rows, so the second goes by its whole path.
        let first = Table::in_section(table.section()) == Some(table);
        let place = if first { table.section() } else { table.path() };
        for id in rows {
            let entry = row(doc, g, table, id);
            list(issue(
                WHOLE,
                entry,
                format!("{place} {id}"),
                why(doc, table, id),
            ));
        }
    }
    issues
}

/// Each section that can't be read as a whole, by its key, and why.
fn sections(doc: &Document) -> Vec<(Cow<'_, str>, Message)> {
    let mut found = Vec::new();
    for (section, stray) in doc.index().strays() {
        let key = key_name(doc.original(), section);
        // Each nebula is a section of its own, and the galaxy lists it.
        if key != keys::NEBULA && unread(doc, section.stmt).is_some() {
            found.push((key, stray.message()));
        }
    }
    for table in Table::all() {
        let scanned = table.inner().and_then(|(above, key)| {
            let stray = doc.scanned_inner(above)?.stray(key)?;
            Some(stray.message())
        });
        let asked = match doc.loaded().found_in(doc, table) {
            Some(Err(error)) => Some(error.reason()),
            _ => None,
        };
        if let Some(reason) = scanned.or(asked) {
            found.push((table.section().into(), reason));
        }
    }
    for (key, stmt) in doc.loaded().found_sections() {
        if let Some(reason) = unread(doc, *stmt) {
            found.push((key.into(), reason));
        }
    }
    found
}

/// Why the statement a save was opened with at `stmt` can't be read as it stands now.
fn unread(doc: &Document, stmt: Span) -> Option<Message> {
    let bytes = doc.current(Anchor::Original(stmt)).ok()?;
    cst::parse(bytes, 0).err().map(|error| error.message())
}

/// Why row `id` of `table`, which can't be read, can't be.
fn why(doc: &Document, table: Table, id: u32) -> Message {
    let anchor = row_anchor(doc, table, id).ok().flatten();
    let bytes = anchor.and_then(|at| doc.current(at).ok());
    let error = bytes.and_then(|bytes| cst::parse(bytes, 0).err());
    error.map_or_else(|| Message::text(""), |error| error.message())
}

/// What `issue` goes by, whatever its entry is called.
fn at(issue: &Issue) -> Option<&str> {
    match issue.message.args.get("at")? {
        MessageArg::Text(at) => Some(at),
        _ => None,
    }
}
