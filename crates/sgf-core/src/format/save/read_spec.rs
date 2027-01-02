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
fn belts_in(node: &Node, src: &[u8]) -> Result<Vec<BeltSpec>, String> {
    each_belt(node, src)
        .map(|(belt, unread)| match unread {
            None => Ok(belt),
            Some(reason) => Err(reason),
        })
        .collect()
}

/// Each belt a parsed system entry lists, in order. One whose radius cannot be read has the
/// radius 0, with the reason: an edit names a belt by its place in the list, so none is left out.
pub(crate) fn each_belt<'n>(
    node: &'n Node,
    src: &'n [u8],
) -> impl Iterator<Item = (BeltSpec, Option<String>)> + 'n {
    let belts = node
        .find(keys::ASTEROID_BELTS, src)
        .map_or(&[][..], Node::children);
    belts.iter().filter(|belt| belt.key.is_none()).map(|belt| {
        let radius = read::number(belt, keys::INNER_RADIUS, src);
        let (inner_radius, unread) = match radius {
            Ok(radius) => (radius, None),
            Err(reason) => (0.0, Some(reason)),
        };
        let kind = read::text(belt, keys::TYPE, src);
        (BeltSpec { kind, inner_radius }, unread)
    })
}

/// The planets system `id`'s entry lists, star first.
pub(crate) fn bodies(doc: &Document, id: u32) -> Result<Vec<u32>, OpError> {
    let anchor = system_statement(doc, id).ok_or(OpError::UnknownSystem(id))?;
    let (node, src) = entity(doc, Subject::System(id), anchor)?;
    Ok(planet_ids(&node, src))
}
