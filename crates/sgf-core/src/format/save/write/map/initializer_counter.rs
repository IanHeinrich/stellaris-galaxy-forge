//! `system_initializer_counter`: how often the game has placed each layout that has
//! `max_instances`, as a `count` list and an `initializer` list side by side. An add of
//! such a layout counts one more, and a removal of it one fewer. An entry an add appended
//! goes again when its count comes back to nothing.

use crate::format::save::read::initializer_counter::{anchor, loaded};
use std::collections::BTreeMap;

use crate::cst::Node;
use crate::document::Document;
use crate::emit::quoted;
use crate::keys;
use crate::ops::{Edit, OpError, Plan};

/// Add each change to its layout's count: an entry at the end for a layout the counter
/// does not list, and none left for one an add appended once its count is back to 0. A save
/// without a counter counts nothing.
pub(crate) fn count(
    plan: &mut Plan,
    doc: &Document,
    changes: &BTreeMap<&str, i64>,
) -> Result<(), OpError> {
    if changes.values().all(|&change| change == 0) {
        return Ok(());
    }
    let Some(anchor) = anchor(doc) else {
        return Ok(());
    };
    let loaded = loaded(doc);
    let edit = plan.edit_record(doc, anchor)?;
    let counter = edit.entity()?.clone();
    let list = |key: &str| {
        counter
            .find(key, &edit.buf)
            .map(|block| block.children().to_vec())
            .ok_or_else(|| edit.parse_error(0, format!("the counter has no {key} list")))
    };
    let (counts, names) = (list(keys::COUNT)?, list(keys::INITIALIZER)?);
    if counts.len() != names.len() {
        return Err(edit.parse_error(0, "the counter lists more counts than initializers"));
    }
    for (&initializer, &change) in changes.iter().filter(|(_, change)| **change != 0) {
        let at = names
            .iter()
            .position(|name| name.scalar_str(&edit.buf) == Some(initializer));
        let Some(at) = at else {
            if change > 0 {
                append(edit, &counter, &counts, &names, initializer, change)?;
            }
            continue;
        };
        let span = counts[at]
            .scalar_span()
            .ok_or_else(|| edit.parse_error(0, "a count is not a number"))?;
        let now: i64 = edit
            .text(span)
            .parse()
            .map_err(|_| edit.parse_error(span.start, "a count is not a number"))?;
        // A hand-edited count can sit below what the adds put on it; none goes below 0.
        let after = (now + change).max(0);
        if after == 0 && !loaded.iter().any(|(name, _)| name == initializer) {
            edit.bytes().remove_statement(counts[at].span());
            edit.bytes().remove_statement(names[at].span());
        } else {
            edit.replace_span(span, after.to_string());
        }
    }
    Ok(())
}

fn append(
    edit: &mut Edit,
    counter: &Node,
    counts: &[Node],
    names: &[Node],
    initializer: &str,
    count: i64,
) -> Result<(), OpError> {
    let block = |key: &str| {
        counter
            .find(key, &edit.buf)
            .map(Node::value_span)
            .ok_or_else(|| edit.parse_error(0, format!("the counter has no {key} list")))
    };
    let (count_block, name_block) = (block(keys::COUNT)?, block(keys::INITIALIZER)?);
    match counts.last() {
        Some(last) => edit.insert(last.span().end, format!(" {count}").into_bytes()),
        None => edit.insert_first(count_block, None, &count.to_string()),
    }
    match names.last() {
        Some(last) => edit
            .bytes()
            .insert_after(last.span().end, &quoted(initializer)),
        None => edit.insert_first(name_block, None, &quoted(initializer)),
    }
    Ok(())
}
