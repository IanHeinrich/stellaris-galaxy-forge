//! The save's pools of unused names: the lists of `random_name_database`, which hold what the
//! galaxy has not named anything yet.

use crate::document::Document;
use crate::lexer::scalar_text;
use crate::ops::rules::check_name;
use crate::overlay::Anchor;
use crate::scan::{self, Value};
use crate::span::Span;
use crate::{cst, keys};

/// The names left in the save's pool of unused star names, in file order; empty when the
/// save has no pool. One an add would refuse is left out.
pub fn free_star_names(doc: &Document) -> Vec<String> {
    free(doc, keys::STAR_NAMES)
}

/// The names left in the save's pool of unused nebula names, in file order; empty when the
/// document has no pool, as a scenario has not.
pub fn free_nebula_names(doc: &Document) -> Vec<String> {
    free(doc, keys::NEBULA_NAMES)
}

/// Every entry of the `lists` pools, as loaded, that holds `name`, list by list in file
/// order, whether an add has since taken it or not.
pub(crate) fn entries(doc: &Document, lists: &[&str], name: &str) -> Vec<Anchor> {
    let src = doc.original();
    lists
        .iter()
        .flat_map(|list| pool(doc, list))
        .filter(|span| scalar_text(span.slice(src)) == name)
        .map(Anchor::Original)
        .collect()
}

fn free(doc: &Document, list: &str) -> Vec<String> {
    let src = doc.original();
    pool(doc, list)
        .into_iter()
        .filter(|&span| !doc.overlay().removed(Anchor::Original(span), src))
        .map(|span| scalar_text(span.slice(src)).into_owned())
        .filter(|name| check_name(name).is_ok())
        .collect()
}

/// Each entry of the `list` pool as loaded, as the span of its name.
fn pool(doc: &Document, list: &str) -> Vec<Span> {
    name_lists(doc, list).into_iter().next().unwrap_or_default()
}

/// Every `key` list of the save's `random_name_database`, as loaded, as the spans of its
/// names; empty when the save has none.
pub(crate) fn name_lists(doc: &Document, key: &str) -> Vec<Vec<Span>> {
    let src = doc.original();
    let Some(Value::Block { open, close }) = doc
        .index()
        .section(keys::RANDOM_NAME_DATABASE)
        .map(|section| section.value)
    else {
        return Vec::new();
    };
    let Ok(database) = scan::scan_range(src, open + 1..close) else {
        return Vec::new();
    };
    database
        .sections_named(key)
        .map(|list| {
            let Value::Block { open, close } = list.value else {
                return Vec::new();
            };
            let Ok(names) = cst::parse(&src[open + 1..close], open + 1) else {
                return Vec::new();
            };
            names
                .children()
                .iter()
                .filter(|entry| entry.key.is_none())
                .filter_map(cst::Node::scalar_span)
                .collect()
        })
        .collect()
}
