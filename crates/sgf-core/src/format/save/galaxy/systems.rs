//! Reading one `galactic_object` entity of a save, and the sectors that own them.

use std::collections::HashMap;

use crate::cst::Node;
use crate::document::Document;
use crate::entity::views::EntityKind;
use crate::format::save::added::{Table, rows};
use crate::format::scenario::FeLinkFlags;
use crate::format::scenario::marauder;
use crate::projections::galaxy::{Lane, Owners, ProjectionError, SystemNode};
use crate::projections::read;
use crate::{as_u32, keys};

/// The modifier a turbulent nebula member carries.
pub(crate) const TURBULENT_NEBULA: &str = "turbulent_nebula";
/// The permanent modifier every nebula member carries.
pub(crate) const NEBULA_CLOAKING: &str = "nebula_cloaking";
/// The modifiers a system's nebula footprint writes, which no other edit writes.
pub const NEBULA_MODIFIERS: [&str; 2] = [NEBULA_CLOAKING, TURBULENT_NEBULA];

/// The one extraction path for a system, used by `build` and `refresh_system`.
pub(super) fn extract(
    id: u32,
    node: &Node,
    src: &[u8],
    owners: &Owners,
) -> Result<SystemNode, ProjectionError> {
    let field = |reason: String| ProjectionError::EntityField {
        section: keys::GALACTIC_OBJECT,
        id: u64::from(id),
        reason,
    };
    let (x, y) = read::coordinate(node, src).map_err(field)?;
    let flags = read::entity_flags(node, src);
    let first_starbase = read::ids(node, keys::STARBASES, src).first().copied();
    let sector = read::scalar_u32(node, keys::SECTOR, src);
    let mut lanes = Vec::new();
    if let Some(hyperlane) = node.find(keys::HYPERLANE, src) {
        for entry in hyperlane.children() {
            let to = read::required(entry, keys::TO, src).map_err(field)?;
            let length = read::required(entry, keys::LENGTH, src).map_err(field)?;
            let bridge = read::scalar(entry, keys::BRIDGE, src) == Some("yes");
            lanes.push(Lane {
                to,
                length,
                bridge,
                stale: false,
            });
        }
    }
    let initializer = read::text(node, keys::INITIALIZER, src);
    Ok(SystemNode {
        id,
        name: read::name(node, src),
        x,
        y,
        height: node
            .find(keys::COORDINATE, src)
            .and_then(|coordinate| read::scalar_f64(coordinate, keys::VISUAL_HEIGHT, src)),
        star_class: read::text(node, keys::STAR_CLASS, src),
        lanes,
        nebula: None,
        bypass_ids: read::ids(node, keys::BYPASSES, src),
        planet_count: as_u32(node.find_all(keys::PLANET, src).count()),
        bodies: None,
        marauder: marauder::role(&initializer),
        initializer,
        spawn_weight: None,
        spawn_modifiers: Vec::new(),
        spawn_script: None,
        spawn_design: None,
        fe_zone: None,
        wormhole_pair: None,
        fe_link: FeLinkFlags::default(),
        home_system: false,
        prevented: Vec::new(),
        position_range: false,
        position_unread: None,
        effect_blocks: 0,
        flags,
        owner: owners.system(first_starbase, sector),
        first_starbase,
        sector,
        added: false,
        turbulent: timed_modifiers(node, src).any(|m| m == TURBULENT_NEBULA),
    })
}

/// The modifier every entry of the node's `timed_modifier.items` names, in file order.
pub(crate) fn timed_modifiers<'a>(node: &'a Node, src: &'a [u8]) -> impl Iterator<Item = &'a str> {
    read::timed_items(node, src)
        .filter_map(|item| read::scalar(item, keys::MODIFIER, src))
        .map(|m| m.trim_matches('"'))
}

/// Sector id → owning country id, from the top-level `sectors` section as it now stands.
pub(super) fn sector_owners(doc: &Document) -> Result<HashMap<u32, u32>, ProjectionError> {
    Ok(rows(doc, Table::Entity(EntityKind::Sector))?
        .iter()
        .filter_map(|row| Some((row.id, read::scalar_u32(&row.node, keys::OWNER, row.src)?)))
        .collect())
}
