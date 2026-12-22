//! A body's landscape: `picture="<key>"`, which the game shows behind the planet view in
//! place of its class's own. A key names the art under `gfx/portraits/environments`, and
//! the game keeps one with no art and shows black.

use crate::format::save::write::place;
use crate::format::save::write::planet_entry::{
    PlanetEntry, named_entity, named_planet, write_quoted,
};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{Form, check_text};
use crate::ops::{Op, OpError, Plan, Planned};
use crate::projections::read;
use crate::session::Session;

pub(crate) fn plan_set(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    landscape: Option<&str>,
) -> Result<Planned, OpError> {
    if let Some(landscape) = landscape {
        check_text("errors.what.landscape", landscape, Form::Bare)?;
    }
    let PlanetEntry { node, src, system } = PlanetEntry::open(s, id)?;
    let held = read::scalar(&node, keys::PICTURE, src).map(str::to_owned);
    if held.as_deref() == landscape {
        let unchanged = match landscape {
            Some(landscape) => {
                Message::new("errors.unchanged.landscape").arg("landscape", landscape)
            }
            None => Message::new("errors.unchanged.no_landscape"),
        };
        return Err(OpError::unchanged(
            unchanged.arg("body", named_entity(&node, src, id)),
        ));
    }

    let edit = plan.edit_planet(&s.doc, id, system)?;
    write_quoted(edit, &place::planet::PICTURE, landscape)?;
    let description = match landscape {
        Some(landscape) => Message::new("ops.gave_landscape").arg("landscape", landscape),
        None => Message::new("ops.took_landscape_off")
            .arg("landscape", held.as_deref().unwrap_or_default()),
    };
    Ok(Planned {
        description: description.arg("body", named_planet(s, id)?),
        inverse: Op::SetBodyLandscape {
            body: id,
            landscape: held,
        },
    })
}
