//! What the readers of a save went past because it can't be read. The save keeps it as it is, and
//! the galaxy and the details do without it.

use std::collections::BTreeSet;

use super::{Issue, IssueCode};
use crate::document::Document;
use crate::entity::views::{EntityAddr, EntityKind};
use crate::format::save::added::Table;
use crate::format::save::system_statement;
use crate::keys;
use crate::lexer::{self, TokenKind};
use crate::message::Message;
use crate::projections::galaxy::{GalaxyGraph, ProjectionError, Skip};

/// One issue per entry or section the galaxy goes without, and one per lane that a system that
/// can't be read has to a system the save no longer holds.
pub(crate) fn unread_entries(doc: &Document, g: &GalaxyGraph) -> Vec<Issue> {
    let skipped = g.skipped();
    let mut issues: Vec<Issue> = skipped.all().map(unread_entry).collect();
    for system in skipped.systems() {
        let bytes = system_statement(doc, system).and_then(|at| doc.current(at).ok());
        for to in lane_ends(bytes.unwrap_or_default()) {
            if !g.systems.contains_key(&to) && !skipped.holds_system(to) {
                issues.push(super::lane_endpoint_missing(system, to));
            }
        }
    }
    issues
}

/// The issue of `skip`. A part of an entry that can't be read leaves the rest of it readable.
pub(crate) fn unread_entry(skip: &Skip) -> Issue {
    let key = match skip.error {
        ProjectionError::EntityField { .. } => "validation.entry_skipped.part",
        _ => "validation.entry_skipped.whole",
    };
    Issue::new(
        IssueCode::EntrySkipped,
        Message::new(key)
            .arg("entry", entry(skip))
            .arg("reason", skip.error.reason()),
        skip.systems.clone(),
    )
}

/// What `skip` is called: `planet 42`, a nebula's name, or the section it stands in.
pub(crate) fn entry(skip: &Skip) -> Message {
    let (section, id) = skip.error.place();
    if let Some(name) = &skip.name {
        return Message::new("validation.entry_skipped.nebula").arg("name", name.as_str());
    }
    match id.filter(|_| section != keys::NEBULA) {
        Some(id) => entry_of(section, id),
        None => Message::text(section),
    }
}

/// What entry `id` of `section` is called: `planet 42`.
pub(crate) fn entry_of(section: &str, id: u64) -> Message {
    let kind = EntityKind::ALL
        .into_iter()
        .find(|&kind| Table::from(kind).section() == section);
    match (kind, u32::try_from(id)) {
        (Some(kind), Ok(id)) => EntityAddr::new(kind, id).message(),
        _ => Message::text(format!("{section} {id}")),
    }
}

/// Each `to=<id>` in `bytes`, a system's entry whose tree can't be read.
fn lane_ends(bytes: &[u8]) -> BTreeSet<u32> {
    let tokens: Vec<_> = lexer::tokens(bytes, 0).collect();
    tokens
        .windows(3)
        .filter(|w| w[1].kind == TokenKind::Eq && w[0].span.slice(bytes) == keys::TO.as_bytes())
        .filter_map(|w| lexer::scalar_text(w[2].span.slice(bytes)).parse().ok())
        .collect()
}
