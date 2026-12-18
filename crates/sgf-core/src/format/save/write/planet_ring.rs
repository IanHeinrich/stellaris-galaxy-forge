//! A save body's ring: the ring bit of `binary_flags` in its `planets.planet` entity. The
//! bit is written whatever the body's class; the game is the judge of what a class draws.
//! A moon is refused one: no save or vanilla initializer writes a ringed moon.

use crate::emit::system::{MOON_FLAG, RING_FLAG};
use crate::format::save::write::planet_entry::{PlanetEntry, named_entity, named_planet, set_flag};
use crate::keys;
use crate::message::Message;
use crate::ops::{Op, OpError, Plan, Planned};
use crate::projections::read;
use crate::session::Session;

pub(crate) fn plan_set(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    ring: bool,
) -> Result<Planned, OpError> {
    let PlanetEntry { node, src, system } = PlanetEntry::open(s, id)?;
    let flags = read::scalar_u32(&node, keys::BINARY_FLAGS, src).unwrap_or(0);
    let held = flags & RING_FLAG != 0;
    if ring && flags & MOON_FLAG != 0 {
        return Err(OpError::RingNotAllowed("errors.what.moon"));
    }
    if held == ring {
        let unchanged = if ring {
            Message::new("errors.unchanged.planet_ring")
        } else {
            Message::new("errors.unchanged.no_planet_ring")
        };
        return Err(OpError::unchanged(
            unchanged.arg("body", named_entity(&node, src, id)),
        ));
    }
    set_flag(plan.edit_planet(&s.doc, id, system)?, RING_FLAG, ring)?;
    let named = named_planet(s, id)?;
    let description = match ring {
        true => Message::new("ops.gave_ring"),
        false => Message::new("ops.took_ring_off"),
    }
    .arg("body", named);
    Ok(Planned {
        description,
        inverse: Op::SetBodyRing {
            body: id,
            ring: held,
        },
    })
}
