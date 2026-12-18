//! A save planet's size: `planet_size` in its `planets.planet` entity, star bodies
//! included. The size is written as given; the game is the judge of what a class allows.

use crate::format::save::write::planet_entry::{PlanetEntry, named_entity, named_planet};
use crate::keys;
use crate::message::Message;
use crate::ops::{Op, OpError, ParseAt, Plan, Planned};
use crate::projections::read;
use crate::session::Session;

pub(crate) fn plan_set(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    size: u32,
) -> Result<Planned, OpError> {
    let system = PlanetEntry::open(s, id)?.system;
    if size == 0 {
        return Err(OpError::ZeroPlanetSize);
    }
    let edit = plan.edit_planet(&s.doc, id, system)?;
    let entity = edit.entity()?;
    let old = read::text(entity, keys::PLANET_SIZE, &edit.buf);
    let old: u32 = old.parse().map_err(|_| {
        let reason = format!("{} {old:?} is not a size", keys::PLANET_SIZE);
        OpError::parse(ParseAt::Body(id), entity.span().start, reason)
    })?;
    if old == size {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.planet_size")
                .arg("body", named_entity(entity, &edit.buf, id))
                .arg("size", old.to_string()),
        ));
    }
    edit.set_scalar(&[keys::PLANET_SIZE], size.to_string())?;
    Ok(Planned {
        description: Message::new("ops.set_body_size")
            .arg("body", named_planet(s, id)?)
            .arg("old", old)
            .arg("new", size),
        inverse: Op::SetBodySize {
            body: id,
            size: old,
        },
    })
}
