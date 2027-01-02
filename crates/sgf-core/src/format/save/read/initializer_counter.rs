//! `system_initializer_counter`: how often the game has placed each layout that has
//! `max_instances`, as a `count` list and an `initializer` list side by side.

use std::collections::BTreeMap;

use crate::cst::Node;
use crate::document::Document;
use crate::format::save::entity_in;
use crate::keys;
use crate::overlay::Anchor;

/// Each layout the save's counter lists, with its count. Empty when the save has none.
pub fn initializer_counts(doc: &Document) -> BTreeMap<String, u32> {
    let Some(anchor) = anchor(doc) else {
        return BTreeMap::new();
    };
    doc.current(anchor)
        .map(|bytes| entries(bytes).into_iter().collect())
        .unwrap_or_default()
}

/// Whether the adds of `initializer` since the file was opened were counted: its count
/// has gone up since.
pub(crate) fn counted(doc: &Document, initializer: &str) -> bool {
    let loaded = loaded(doc)
        .into_iter()
        .find(|(name, _)| name == initializer)
        .map_or(0, |(_, count)| count);
    initializer_counts(doc)
        .get(initializer)
        .is_some_and(|&count| count > loaded)
}

pub(crate) fn anchor(doc: &Document) -> Option<Anchor> {
    let section = doc.index().section(keys::SYSTEM_INITIALIZER_COUNTER)?;
    Some(Anchor::Original(section.stmt))
}

/// The counter's entries as the file was opened.
pub(crate) fn loaded(doc: &Document) -> Vec<(String, u32)> {
    doc.index()
        .section(keys::SYSTEM_INITIALIZER_COUNTER)
        .map(|section| entries(section.stmt.slice(doc.original())))
        .unwrap_or_default()
}

/// The counter statement's entries, as (initializer, count) in file order.
fn entries(bytes: &[u8]) -> Vec<(String, u32)> {
    let Ok(Some(counter)) = entity_in(bytes) else {
        return Vec::new();
    };
    let list = |key: &str| -> Vec<&Node> {
        counter
            .find(key, bytes)
            .map(|block| block.children().iter().collect())
            .unwrap_or_default()
    };
    list(keys::INITIALIZER)
        .into_iter()
        .zip(list(keys::COUNT))
        .filter_map(|(name, count)| {
            Some((
                name.scalar_str(bytes)?.to_owned(),
                count.scalar_str(bytes)?.parse().ok()?,
            ))
        })
        .collect()
}
