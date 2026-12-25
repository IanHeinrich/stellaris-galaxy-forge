//! What a system's entry lists, read back as a spec holds it: its belts and its bodies.

use crate::cst::Node;
use crate::document::Document;
use crate::format::save::galaxy::bodies::planet_ids;
use crate::format::save::system_spec::BeltSpec;
use crate::format::save::{entity, system_statement};
use crate::keys;
use crate::ops::{OpError, Subject};
pub(crate) use crate::projections::geometry::written_angle;
use crate::projections::read;

/// The belts system `id`'s entry lists, in order.
pub(crate) fn belts(doc: &Document, id: u32) -> Result<Vec<BeltSpec>, OpError> {
    let anchor = system_statement(doc, id).ok_or(OpError::UnknownSystem(id))?;
    let subject = Subject::System(id);
    let (node, src) = entity(doc, subject, anchor)?;
    belts_in(&node, src).map_err(|reason| subject.parse_error(0, reason))
}

/// The belts a parsed system entry lists, in order; the reason when a belt's radius
/// cannot be read.
pub(crate) fn belts_in(node: &Node, src: &[u8]) -> Result<Vec<BeltSpec>, String> {
    let Some(block) = node.find(keys::ASTEROID_BELTS, src) else {
        return Ok(Vec::new());
    };
    block
        .children()
        .iter()
        .filter(|belt| belt.key.is_none())
        .map(|belt| {
            Ok(BeltSpec {
                kind: read::text(belt, keys::TYPE, src),
                inner_radius: read::required(belt, keys::INNER_RADIUS, src)?,
            })
        })
        .collect()
}

/// The planets system `id`'s entry lists, star first.
pub(crate) fn bodies(doc: &Document, id: u32) -> Result<Vec<u32>, OpError> {
    let anchor = system_statement(doc, id).ok_or(OpError::UnknownSystem(id))?;
    let (node, src) = entity(doc, Subject::System(id), anchor)?;
    Ok(planet_ids(&node, src))
}
