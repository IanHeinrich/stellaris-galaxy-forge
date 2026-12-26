//! The lines that name a trait: a leader's own `traits="<key>"`, and the `trait="<key>"` of a
//! species' `traits` block.

use crate::cst::Node;
use crate::ops::{Edit, OpError};
use crate::span::Span;

/// A line `<key>="<trait>"`.
pub(crate) struct TraitLine {
    pub key: String,
    pub line: Span,
    pub value: Span,
}

/// The `key` lines of the block at `path` below the entity (the entity itself for none), each
/// naming a trait, in file order; none where the entity has no such block.
pub(crate) fn trait_lines(
    edit: &Edit,
    path: &[&str],
    key: &str,
) -> Result<Vec<TraitLine>, OpError> {
    let mut block = edit.entity()?;
    for name in path {
        let Some(found) = block.find(name, &edit.buf) else {
            return Ok(Vec::new());
        };
        block = found;
    }
    let read = |line: &Node| {
        Some(TraitLine {
            key: line.scalar_str(&edit.buf)?.to_owned(),
            line: line.span(),
            value: line.scalar_span()?,
        })
    };
    Ok(block.find_all(key, &edit.buf).filter_map(read).collect())
}

/// Take every one of those lines naming trait `removed` out, and return whether there was one.
pub(crate) fn drop_trait(
    edit: &mut Edit,
    path: &[&str],
    key: &str,
    removed: &str,
) -> Result<bool, OpError> {
    let mut held = trait_lines(edit, path, key)?;
    held.retain(|each| each.key == removed);
    for each in &held {
        edit.bytes().remove_statement(each.line);
    }
    Ok(!held.is_empty())
}
