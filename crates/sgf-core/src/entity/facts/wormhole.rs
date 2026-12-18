//! What a `natural_wormholes` row says about itself, and what its bypass adds: the bypass's
//! type and the system at its other end.

use crate::cst::Node;
use crate::document::Document;
use crate::entity::facts::{Sheet, reference};
use crate::entity::views::EntityKind;
use crate::format::save::added::Table;
use crate::format::save::added::{row, rows};
use crate::format::save::galaxy::bypasses::NATURAL;
use crate::keys;
use crate::number;
use crate::projections::geometry::{normalised, written_angle};
use crate::projections::read;

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct WormholeFacts {
    /// Its bypass's `type`, such as `wormhole` or `shroud_tunnel`; empty when the save holds
    /// no such bypass.
    pub kind: String,
    /// `coordinate.origin`: the system it stands in.
    pub origin: Option<u32>,
    /// The system its bypass's `linked_to` stands in.
    pub partner: Option<u32>,
    /// `coordinate` x/y, relative to the star.
    pub at: Option<(f64, f64)>,
    pub bypass: Option<u32>,
}

pub(crate) fn read(doc: &Document, node: &Node, src: &[u8]) -> WormholeFacts {
    let bypass = reference(node, keys::BYPASS, src);
    let (kind, linked_to) = bypass
        .and_then(|id| row(doc, Table::Bypass, id).ok().flatten())
        .map_or_else(Default::default, |row| {
            (
                read::text(&row.node, keys::TYPE, row.src),
                reference(&row.node, keys::LINKED_TO, row.src),
            )
        });
    WormholeFacts {
        kind,
        origin: read::origin(node, src).filter(|&id| id != crate::NULL_ID),
        partner: linked_to.and_then(|linked| system_of(doc, linked)),
        at: read::coordinate(node, src).ok(),
        bypass,
    }
}

/// The system the `natural_wormholes` row standing for `bypass` is in.
fn system_of(doc: &Document, bypass: u32) -> Option<u32> {
    rows(doc, NATURAL).ok()?.iter().find_map(|row| {
        if read::scalar_u32(&row.node, keys::BYPASS, row.src) != Some(bypass) {
            return None;
        }
        read::origin(&row.node, row.src).filter(|&id| id != crate::NULL_ID)
    })
}

/// Distance and angle are about the star, as `MoveWormhole` takes them.
pub(crate) fn sheet(facts: &WormholeFacts) -> Sheet {
    let mut sheet = Sheet::default();
    if !facts.kind.is_empty() {
        sheet.borrowed("core.field.type", facts.kind.clone());
    }
    if let Some(origin) = facts.origin {
        sheet.reference(
            "core.field.system",
            EntityKind::System,
            origin,
            &[keys::COORDINATE, keys::ORIGIN],
        );
    }
    if let Some(partner) = facts.partner {
        sheet.borrowed_reference("core.field.linked_to", EntityKind::System, partner);
    }
    if let Some((x, y)) = facts.at {
        let distance = x.hypot(y);
        let angle = normalised(written_angle((0.0, 0.0), (x, y), distance));
        sheet.fact(
            "core.field.distance",
            &number(distance),
            &[keys::COORDINATE],
        );
        sheet.fact(
            "core.field.angle",
            &format!("{}°", number(angle)),
            &[keys::COORDINATE],
        );
    }
    if let Some(bypass) = facts.bypass {
        sheet.fact("core.field.bypass", &bypass.to_string(), &[keys::BYPASS]);
    }
    sheet
}
