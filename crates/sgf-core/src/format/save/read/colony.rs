//! The colony a planet or an arkship holds.

use crate::NULL_ID;
use crate::cst::Node;
use crate::document::Document;
use crate::format::save::read::table_rows::{Found, is_live, live, some_id};
use crate::keys;
use crate::ops::OpError;
use crate::projections::read;
use crate::validate::links::Table;

/// The colony the planet or ship whose entity is `node` holds. The game leaves the key on a planet
/// whose colony is gone, so an id the `colony` table has no live row for is no colony.
pub(crate) fn colony_of(doc: &Document, node: &Node, src: &[u8]) -> Option<u32> {
    read::scalar_u32(node, keys::COLONY, src).filter(|&id| id != NULL_ID && stands(doc, id))
}

/// Whether colony `id` is live. A 3.x save has no `colony` table to say, and there it is.
pub(crate) fn stands(doc: &Document, id: u32) -> bool {
    doc.index().section(keys::COLONY).is_none() || is_live(doc, Table::Colony, id).unwrap_or(false)
}

/// The leaders posted at colony `colony`: its governor and the commanders of those of `armies`.
pub(crate) fn posted(doc: &Document, colony: &Found, armies: &[u32]) -> Result<Vec<u32>, OpError> {
    let mut leaders = Vec::new();
    for &army in armies {
        if let Some(army) = live(doc, Table::Army, army)? {
            leaders.extend(some_id(&army.node, keys::LEADER, army.src));
        }
    }
    leaders.extend(some_id(&colony.node, keys::GOVERNOR, colony.src));
    Ok(leaders)
}
