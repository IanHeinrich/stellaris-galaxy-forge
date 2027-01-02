//! What an empire believes and the lists of its government.

use crate::cst::Node;
use crate::{Span, keys};

/// The `ethos` of the country `entity` where it is a block.
pub(crate) fn ethos<'n>(entity: &'n Node, src: &[u8]) -> Option<&'n Node> {
    block(entity, keys::ETHOS, src)
}

/// The `government` of the country `entity` where it is a block.
pub(crate) fn government<'n>(entity: &'n Node, src: &[u8]) -> Option<&'n Node> {
    block(entity, keys::GOVERNMENT, src)
}

pub(crate) fn block<'n>(node: &'n Node, key: &str, src: &[u8]) -> Option<&'n Node> {
    node.find(key, src)
        .filter(|block| block.scalar_span().is_none())
}

/// A key a list or a repeated line holds.
pub(crate) struct Held {
    /// The whole statement, `ethic="…"` or the bare `"…"` of a list.
    pub(crate) statement: Span,
    /// The key as written, in its quotes.
    pub(crate) value: Span,
    pub(crate) key: String,
}

fn held<'n>(statements: impl Iterator<Item = &'n Node>, src: &[u8]) -> Vec<Held> {
    statements
        .filter_map(|statement| {
            Some(Held {
                statement: statement.span(),
                value: statement.scalar_span()?,
                key: statement.scalar_str(src)?.to_owned(),
            })
        })
        .collect()
}

/// The `key` lines of `node`.
pub(crate) fn lines(node: &Node, key: &str, src: &[u8]) -> Vec<Held> {
    held(node.find_all(key, src), src)
}

/// The keys of the list block `list`.
pub(crate) fn items(list: &Node, src: &[u8]) -> Vec<Held> {
    held(
        list.children().iter().filter(|item| item.key.is_none()),
        src,
    )
}

/// The ethics `ethos` holds, and whether each is a line of its own key: `ethic="…"` lines up to
/// 4.4, the items of an `ethics` list from 4.5.
pub(crate) fn held_ethics(ethos: &Node, src: &[u8]) -> (Vec<Held>, bool) {
    match block(ethos, keys::ETHICS, src) {
        Some(list) => (items(list, src), false),
        None => (lines(ethos, keys::ETHIC, src), true),
    }
}

pub(crate) fn keys_of(held: Vec<Held>) -> Vec<String> {
    held.into_iter().map(|held| held.key).collect()
}

/// The ethics of the country `entity`, in file order; `None` for one with no ethos.
pub(crate) fn ethics(entity: &Node, src: &[u8]) -> Option<Vec<String>> {
    Some(keys_of(held_ethics(ethos(entity, src)?, src).0))
}

/// The keys of the list `key` of `node`, in file order.
pub(crate) fn listed(node: &Node, key: &str, src: &[u8]) -> Vec<String> {
    block(node, key, src).map_or_else(Vec::new, |list| keys_of(items(list, src)))
}
