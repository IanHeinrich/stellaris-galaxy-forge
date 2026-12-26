//! What clearing a system for a ring world takes.

use crate::entity::facts::megastructure;
use crate::format::save::added::rows;
use crate::format::save::read::bodies::frame;
use crate::format::save::read::colony::colony_of;
use crate::format::save::read::megastructures::MEGASTRUCTURES;
use crate::format::save::read::planet_entry::body_is_star;
use crate::format::save::read::table_rows::some_id;
use crate::format::save::ring_world::is_segment;
use crate::format::save::{entity, planet_entity, system_statement};
use crate::keys;
use crate::ops::{OpError, Subject};
use crate::projections::geometry::{Body, descendants};
use crate::projections::read;
use crate::session::Session;
use crate::views::{ClearedMegastructure, RingWorldClearing};

/// What clearing `system` for a ring world takes, as the game's frame clears it: every body
/// that is not a star and every belt, with the megastructure rows that name them, which go
/// first, and the uncolonised bodies a starbase orbits, which
/// [`crate::session::SaveQueries::ring_world_op`] refuses to clear.
/// The segments of a ring world the system holds already stay, with what orbits them, and
/// so do its rows.
pub(crate) fn clearing(s: &Session, system: u32) -> Result<RingWorldClearing, OpError> {
    let anchor = system_statement(&s.doc, system).ok_or(OpError::UnknownSystem(system))?;
    let stored = frame(s, system)?;
    let bodies: Vec<Body> = stored.iter().map(|b| b.body).collect();
    let mut kept = Vec::new();
    let mut going = Vec::new();
    for body in &stored {
        let (node, src) = planet_entity(&s.doc, body.body.id)?;
        if is_segment(&read::text(&node, keys::PLANET_CLASS, src)) {
            kept.push(body.body.id);
            kept.extend(descendants(&bodies, body.body.id));
        } else if !body_is_star(s, &stored, body.body.id)? {
            going.push(body.body.id);
        }
    }
    going.retain(|id| !kept.contains(id));
    // Moons go before the planets they orbit, so that a body added this session, which
    // `DeleteBody` refuses while it has moons, has none left when its turn comes.
    let mut depths: Vec<(u32, usize)> = going
        .iter()
        .map(|&id| (id, depth(&bodies, &going, id)))
        .collect();
    depths.sort_by_key(|&(_, depth)| std::cmp::Reverse(depth));
    let going: Vec<u32> = depths.iter().map(|&(id, _)| id).collect();
    let moons = depths.iter().filter(|&&(_, depth)| depth > 0).count();
    let mut colonies = Vec::new();
    let mut starbase_bodies = Vec::new();
    for &id in &going {
        let (node, src) = planet_entity(&s.doc, id)?;
        if colony_of(&s.doc, &node, src).is_some() {
            colonies.push(id);
        } else if some_id(&node, keys::ORBITAL_DEFENCE, src).is_some() {
            starbase_bodies.push(id);
        }
    }
    let mut megastructures = Vec::new();
    for row in rows(&s.doc, MEGASTRUCTURES)? {
        let facts = megastructure::read(&row.node, row.src);
        if let Some(body) = facts
            .planet
            .filter(|body| going.contains(body) && !s.ring_world_types().is_ring_row(&facts.kind))
        {
            megastructures.push(ClearedMegastructure { id: row.id, body });
        }
    }
    let (node, src) = entity(&s.doc, Subject::System(system), anchor)?;
    let belts = node.find(keys::ASTEROID_BELTS, src).map_or(0, |block| {
        block.children().iter().filter(|c| c.key.is_none()).count()
    });
    Ok(RingWorldClearing {
        system,
        bodies: going,
        moons: u32::try_from(moons).unwrap_or(u32::MAX),
        colonies,
        belts: u32::try_from(belts).unwrap_or(u32::MAX),
        starbase_bodies,
        megastructures,
    })
}

/// How many of the bodies `going` body `id` orbits, one inside another.
fn depth(bodies: &[Body], going: &[u32], id: u32) -> usize {
    let mut depth = 0;
    let mut at = id;
    while let Some(parent) = bodies
        .iter()
        .find(|b| b.id == at)
        .and_then(|b| b.parent)
        .filter(|p| going.contains(p))
    {
        depth += 1;
        at = parent;
        if depth > bodies.len() {
            break;
        }
    }
    depth
}
