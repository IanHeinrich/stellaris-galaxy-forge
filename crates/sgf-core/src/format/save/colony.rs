//! The colony a planet or an arkship holds.

use crate::NULL_ID;
use crate::cst::Node;
use crate::document::Document;
use crate::format::save::write::table_rows::is_live;
use crate::keys;
use crate::ops::SavedTable;
use crate::projections::read;

/// The colony the planet or ship whose entity is `node` holds. The game leaves the key on a planet
/// whose colony is gone, so an id the `colony` table has no live row for is no colony.
pub(crate) fn colony_of(doc: &Document, node: &Node, src: &[u8]) -> Option<u32> {
    read::scalar_u32(node, keys::COLONY, src).filter(|&id| id != NULL_ID && stands(doc, id))
}

/// Whether colony `id` is live. A 3.x save has no `colony` table to say, and there it is.
pub(crate) fn stands(doc: &Document, id: u32) -> bool {
    doc.index().section(keys::COLONY).is_none()
        || is_live(doc, SavedTable::Colony, id).unwrap_or(false)
}
