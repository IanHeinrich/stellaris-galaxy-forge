//! A save's orbit lines: the top-level `orbital_line` table and the ids each system lists in
//! its own `orbital_line`. No planet entry names a line, so a line outlives the planet it was
//! made for.

use crate::NULL_ID;
use crate::cst::Node;
use crate::document::Document;
use crate::format::save::added::{Table, row};
use crate::keys;
use crate::ops::LineCoordinate;
use crate::overlay::Anchor;
use crate::projections::galaxy::ProjectionError;
use crate::projections::read;
use crate::views::details::OrbitLine;

/// One line as its entry stands, with the slot it stands in.
pub(crate) struct Stood {
    pub line: OrbitLine,
    /// Its coordinate's `origin`; `None` for the null id.
    pub origin: Option<u32>,
    pub anchor: Anchor,
}

impl Stood {
    /// Where the entry stands, as an inverse writes it back.
    pub fn coordinate(&self) -> LineCoordinate {
        LineCoordinate {
            at: self.line.at,
            origin: self.origin,
        }
    }
}

/// The ids system `node` lists in its `orbital_line`, in order.
pub(crate) fn listed(node: &Node, src: &[u8]) -> Vec<u32> {
    let Some(list) = node.find(keys::ORBITAL_LINE, src) else {
        return Vec::new();
    };
    list.children()
        .iter()
        .filter(|item| item.key.is_none())
        .filter_map(|item| item.scalar_str(src)?.parse().ok())
        .collect()
}

/// Line `id`'s entry; `None` when the table holds no live entry with that id, or one with no
/// orbit.
pub(crate) fn entry(doc: &Document, id: u32) -> Result<Option<Stood>, ProjectionError> {
    let Some(row) = row(doc, Table::OrbitalLine, id)? else {
        return Ok(None);
    };
    let Some(orbit) = read::scalar_f64(&row.node, keys::ORBIT, row.src) else {
        return Ok(None);
    };
    let around = read::scalar_u32(&row.node, keys::MOON_OF, row.src).filter(|&id| id != NULL_ID);
    let at = read::coordinate(&row.node, row.src).unwrap_or((0.0, 0.0));
    let origin = read::origin(&row.node, row.src).filter(|&id| id != NULL_ID);
    Ok(Some(Stood {
        line: OrbitLine {
            id,
            orbit,
            around,
            at,
        },
        origin,
        anchor: row.anchor,
    }))
}

/// The lines system `node` lists that the table holds, in the list's order.
pub(crate) fn of_system(
    doc: &Document,
    node: &Node,
    src: &[u8],
) -> Result<Vec<Stood>, ProjectionError> {
    let mut lines = Vec::new();
    for id in listed(node, src) {
        lines.extend(entry(doc, id)?);
    }
    Ok(lines)
}
