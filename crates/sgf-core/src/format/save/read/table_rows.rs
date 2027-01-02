//! The rows of a save's tables: where one stands, whether it is live, which ones hold a value,
//! and the ids a row names.

use std::collections::HashSet;

use memchr::memmem::Finder;

use crate::NULL_ID;
use crate::cst::Node;
use crate::document::Document;
use crate::format::save::alloc::{self, TableEnd};
use crate::format::save::loaded::loaded_rows;
use crate::format::save::searched;
use crate::format::save::{entity_at, planet_statement, system_statement};
use crate::ops::{OpError, Subject};
use crate::overlay::Anchor;
use crate::projections::read;
use crate::scan::Value;
use crate::validate::links::Table;

/// Where entity `id` of `table` stands now: one an op added, one the file held, or the tombstone
/// of either.
pub(crate) fn locate(doc: &Document, table: Table, id: u32) -> Result<Option<Anchor>, OpError> {
    match table {
        Table::System => return Ok(system_statement(doc, id)),
        Table::Planet => return Ok(planet_statement(doc, id)?),
        _ => {}
    }
    if let Some(anchor) = doc.added().get(table, id) {
        return Ok(Some(anchor));
    }
    let Some((index, key)) = table.loaded(doc)? else {
        return Ok(None);
    };
    // The slot of a dead row the file held may hold one an op added since.
    let held = index.entity(key, u64::from(id));
    let held = held.map(|entity| Anchor::Original(entity.stmt));
    if let Some(anchor) = held.filter(|&slot| !doc.added().holds(slot)) {
        return Ok(Some(anchor));
    }
    if !matches!(index.section(key), Some(section) if matches!(section.value, Value::Block { .. }))
    {
        return Ok(None);
    }
    let rows = alloc::appended(doc, TableEnd::of(doc, table)?.at());
    Ok(rows.iter().find(|row| row.id == id).map(|row| row.anchor))
}

/// The top-level statement `key`.
pub(crate) fn whole(doc: &Document, key: &str) -> Option<Anchor> {
    let section = doc.index().section(key)?;
    Some(Anchor::Original(section.stmt))
}

/// A line `key=<id>` per id, which passes over a row whose original bytes name none of the ids
/// before it is parsed. With `key` empty, a line matches the id under any key.
pub(crate) struct IdLines {
    /// The one line, or the `key=` each of several opens with.
    opening: Finder<'static>,
    /// The ids in decimal, when there are several: a search for each line on its own would read
    /// a late save's planets once per id.
    ids: Option<HashSet<Vec<u8>>>,
}

impl IdLines {
    pub(crate) fn new(key: &str, ids: &[u32]) -> Self {
        let (opening, ids) = match ids {
            [id] => (format!("{key}={id}\n"), None),
            _ => {
                let ids = ids.iter().map(|id| id.to_string().into_bytes());
                (format!("{key}="), Some(ids.collect()))
            }
        };
        Self {
            opening: Finder::new(opening.as_bytes()).into_owned(),
            ids,
        }
    }

    /// Whether `bytes` hold one of the lines.
    pub(crate) fn found_in(&self, bytes: &[u8]) -> bool {
        let Some(ids) = &self.ids else {
            return self.opening.find(bytes).is_some();
        };
        let opening = self.opening.needle().len();
        !ids.is_empty()
            && self.opening.find_iter(bytes).any(|at| {
                let value = &bytes[at + opening..];
                let digits = value.iter().take_while(|b| b.is_ascii_digit()).count();
                value.get(digits) == Some(&b'\n') && ids.contains(&value[..digits])
            })
    }
}

/// The live rows of `table`, one the file held and no op wrote, whose original bytes `bytes`
/// accepts and whose current entity `keep` accepts.
pub(crate) fn live_where<'d>(
    doc: &'d Document,
    table: Table,
    bytes: impl Fn(&[u8]) -> bool,
    keep: impl Fn(&Node, &[u8]) -> bool,
) -> Result<Vec<(u32, Found<'d>)>, OpError> {
    searched::note(table);
    let src = doc.original();
    let mut found = Vec::new();
    for entity in loaded_rows(doc, table)? {
        let Ok(id) = u32::try_from(entity.id) else {
            continue;
        };
        if !bytes(entity.stmt.slice(src)) {
            continue;
        }
        if let Some(row) = live(doc, table, id)?
            && keep(&row.node, row.src)
        {
            found.push((id, row));
        }
    }
    Ok(found)
}

/// The live entity entity `id` of `table` stands for now, with its statement.
pub(crate) fn live(doc: &Document, table: Table, id: u32) -> Result<Option<Found<'_>>, OpError> {
    let Some(anchor) = locate(doc, table, id)? else {
        return Ok(None);
    };
    let found = entity_at(doc, anchor)
        .map_err(|e| Subject::Record(anchor).parse_error(e.offset, e.reason))?;
    Ok(found.map(|(node, src)| Found { anchor, node, src }))
}

/// Whether entity `id` of `table` is live, read off the brace its entry opens with: [`live`]
/// parses the whole of it, and a late save's country is megabytes.
pub(crate) fn is_live(doc: &Document, table: Table, id: u32) -> Result<bool, OpError> {
    let Some(anchor) = locate(doc, table, id)? else {
        return Ok(false);
    };
    let mut entry = doc.current(anchor)?.splitn(2, |&b| b == b'=');
    let value = entry.nth(1).unwrap_or_default();
    Ok(value.trim_ascii_start().starts_with(b"{"))
}

pub(crate) struct Found<'a> {
    pub(crate) anchor: Anchor,
    pub(crate) node: Node,
    pub(crate) src: &'a [u8],
}

/// `node.<key>` as an id, `None` when it is missing or the null id.
pub(crate) fn some_id(node: &Node, key: &str, src: &[u8]) -> Option<u32> {
    read::scalar_u32(node, key, src).filter(|&id| id != NULL_ID)
}

/// `node.<key>` as a list of ids, the null id left out.
pub(crate) fn some_ids(node: &Node, key: &str, src: &[u8]) -> Vec<u32> {
    read::ids(node, key, src)
        .into_iter()
        .filter(|&id| id != NULL_ID)
        .collect()
}
