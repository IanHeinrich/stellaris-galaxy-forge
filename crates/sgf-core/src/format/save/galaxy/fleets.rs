//! Where a fleet stands and what it orbits, read from the bytes now standing for it.

use crate::cst::Node;
use crate::document::Document;
use crate::entity::views::EntityKind;
use crate::format::save::entity_at;
use crate::keys;
use crate::overlay::Anchor;
use crate::projections::read;
use crate::scan::Value;
use crate::validate::links::Table;

/// The `movement_manager.state` of a fleet that stands still.
pub(crate) const IDLE: &str = "move_idle";

/// Where fleet `fleet` stands, from the bytes now standing for it: the system its
/// `movement_manager.coordinate` names, and the point when it writes one. `None` for a fleet
/// the save does not hold, or one whose coordinate names no system.
pub(crate) fn position(doc: &Document, fleet: u32) -> Option<(u32, Option<(f64, f64)>)> {
    let anchor = record(doc, EntityKind::Fleet, fleet)?;
    let (node, src) = entity_at(doc, anchor).ok()??;
    let movement = node.find(keys::MOVEMENT_MANAGER, src)?;
    Some((
        read::origin(movement, src)?,
        read::coordinate(movement, src).ok(),
    ))
}

/// The planet fleet `fleet` orbits, from the bytes now standing for it: its
/// `movement_manager.orbit.orbitable.planet`. `None` for a fleet that orbits no planet.
pub(crate) fn orbited_planet(doc: &Document, fleet: u32) -> Option<u32> {
    let anchor = record(doc, EntityKind::Fleet, fleet)?;
    let (node, src) = entity_at(doc, anchor).ok()??;
    orbited(node.find(keys::MOVEMENT_MANAGER, src)?, src)
}

fn orbited(movement: &Node, src: &[u8]) -> Option<u32> {
    let orbitable = movement
        .find(keys::ORBIT, src)?
        .find(keys::ORBITABLE, src)?;
    read::scalar_u32(orbitable, keys::PLANET, src).filter(|&id| id != crate::NULL_ID)
}

/// Where a fleet is in one system. Each is `None` where the save does not say, or says a place
/// outside the system.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Movement {
    pub at: Option<(f64, f64)>,
    /// Where it is going next, for a fleet on its way.
    pub heading: Option<(f64, f64)>,
    /// The planet it orbits.
    pub orbits: Option<u32>,
}

/// Where the fleet entity `fleet` stands in system `system`, and what it heads for and orbits
/// there.
pub(crate) fn movement(fleet: &Node, src: &[u8], system: u32) -> Movement {
    let Some(movement) = fleet.find(keys::MOVEMENT_MANAGER, src) else {
        return Movement::default();
    };
    let here = |holder: &Node| {
        read::coordinate(holder, src)
            .ok()
            .filter(|_| read::origin(holder, src) == Some(system))
    };
    let Some(at) = here(movement) else {
        return Movement::default();
    };
    let next = || {
        movement
            .find(keys::PATH, src)
            .and_then(|path| path.children().iter().find_map(here))
            .or_else(|| movement.find(keys::TARGET, src).and_then(here))
    };
    let moving = read::scalar(movement, keys::STATE, src).is_some_and(|state| state != IDLE);
    Movement {
        at: Some(at),
        heading: moving.then(next).flatten(),
        orbits: orbited(movement, src),
    }
}

/// The statement of entity `id` of `kind`, whose table is a top-level section: one an op added,
/// or the one loaded; `None` for one the save does not hold or was opened with as a tombstone.
pub(crate) fn record(doc: &Document, kind: EntityKind, id: u32) -> Option<Anchor> {
    doc.added().get(kind, id).or_else(|| {
        doc.index()
            .entity(Table::from(kind).section(), u64::from(id))
            .filter(|e| matches!(e.value, Value::Block { .. }))
            .map(|e| Anchor::Original(e.stmt))
    })
}
