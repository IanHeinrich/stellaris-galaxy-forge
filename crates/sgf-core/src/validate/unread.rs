//! What the readers of a save went past because it can't be read. The save keeps it as it is, and
//! the galaxy and the details do without it.

mod found;
mod name;

use std::collections::BTreeSet;

use super::{Issue, IssueCode};
use crate::document::Document;
use crate::format::save::system_statement;
use crate::keys;
use crate::lexer::{self, TokenKind};
use crate::message::Message;
use crate::projections::galaxy::{GalaxyGraph, ProjectionError, Skip};
use crate::validate::links::Table;

pub use found::Looked;
pub(crate) use found::found;
pub(crate) use name::{entry, nebula, row, section, statement};

/// One issue per entry or section the galaxy goes without, and one per lane that a system that
/// can't be read has to a system the save no longer holds.
pub(crate) fn unread_entries(doc: &Document, g: &GalaxyGraph) -> Vec<Issue> {
    let skipped = g.skipped();
    let mut issues: Vec<Issue> = (skipped.all())
        .map(|skip| unread_entry(doc, g, skip))
        .collect();
    for system in skipped.systems() {
        for to in lane_ends(doc, system) {
            if !g.systems.contains_key(&to) && !skipped.holds_system(to) {
                issues.push(super::lane_endpoint_missing(system, to));
            }
        }
    }
    issues
}

/// The issue of `skip`, in the systems of `g` it stands in. A part of an entry that can't be read
/// leaves the rest of it readable. Why it can't be read is its `detail`, which no player reads, and
/// `at` is what it goes by whatever it is called.
pub(crate) fn unread_entry(doc: &Document, g: &GalaxyGraph, skip: &Skip) -> Issue {
    let (section, id) = skip.error.place();
    let system = id.filter(|_| section == keys::GALACTIC_OBJECT);
    let unplaced = system
        .and_then(|id| g.systems.get(&u32::try_from(id).ok()?))
        .is_some_and(|system| !system.knows_place());
    let key = match skip.error {
        ProjectionError::EntityField { .. } if unplaced => "validation.entry_skipped.position",
        ProjectionError::EntityField { .. } => "validation.entry_skipped.part",
        _ => "validation.entry_skipped.whole",
    };
    let at = id.map_or_else(|| section.to_owned(), |id| format!("{section} {id}"));
    let systems = skip.systems.iter().copied();
    let mut issue = issue(key, entry(doc, g, skip), at, skip.error.reason());
    issue.systems = systems.filter(|id| g.systems.contains_key(id)).collect();
    issue
}

/// The issue that says `key` of `entry`, which stands at `at`, for the reason `detail`.
fn issue(key: &'static str, entry: Message, at: String, detail: Message) -> Issue {
    let message = Message::new(key).arg("entry", entry);
    let message = message.arg("at", at).arg("detail", detail);
    Issue::new(IssueCode::EntrySkipped, message, Vec::new())
}

/// Each system that `system`, whose tree can't be read, still says it has a lane to.
pub(crate) fn lane_ends(doc: &Document, system: u32) -> BTreeSet<u32> {
    let bytes = system_statement(doc, system).and_then(|at| doc.current(at).ok());
    ids_after(bytes.unwrap_or_default(), keys::TO)
}

/// Each id in `bytes`, which can't be read as a whole, that stands behind `key` and an `=`.
pub(crate) fn ids_after(bytes: &[u8], key: &str) -> BTreeSet<u32> {
    let tokens: Vec<_> = lexer::tokens(bytes, 0).collect();
    tokens
        .windows(3)
        .filter(|w| w[1].kind == TokenKind::Eq && w[0].span.slice(bytes) == key.as_bytes())
        .filter_map(|w| lexer::scalar_text(w[2].span.slice(bytes)).parse().ok())
        .collect()
}

/// The block behind the first `key` in `bytes`, which can't be read as a whole, to its closing brace
/// or to the end where it has none.
pub(crate) fn block<'b>(bytes: &'b [u8], key: &str) -> Option<&'b [u8]> {
    let at = memchr::memmem::find_iter(bytes, key).find(|&at| {
        let before = at
            .checked_sub(1)
            .is_none_or(|at| bytes[at].is_ascii_whitespace());
        before && bytes[at + key.len()..].starts_with(b"=")
    })?;
    let from = at + key.len() + 1;
    let mut depth = 0_usize;
    for token in lexer::tokens(&bytes[from..], 0) {
        match token.kind {
            TokenKind::LBrace => depth += 1,
            TokenKind::RBrace if depth <= 1 => return Some(&bytes[from..from + token.span.end]),
            TokenKind::RBrace => depth -= 1,
            _ => {}
        }
    }
    Some(&bytes[from..])
}

/// `planet 42`, as an error that says the save lacks it calls row `id` of `table`.
pub(crate) fn kind_and_id(table: Table, id: u32) -> Message {
    use crate::entity::views::{EntityAddr, EntityKind};
    let kind = EntityKind::ALL
        .into_iter()
        .find(|&kind| Table::from(kind) == table);
    kind.map_or_else(
        || Message::text(format!("{} {id}", table.section())),
        |kind| EntityAddr::new(kind, id).message(),
    )
}
