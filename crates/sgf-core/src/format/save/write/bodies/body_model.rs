//! A save body's model: `entity_name="<entity>"` on the line after its `entity=N`, the
//! index of its class's random variant, which stays. The game draws the named model on any
//! class, whatever bit 2 of `binary_flags` says. That bit marks a model an initializer set,
//! so a model is written without it, as `set_planet_entity` writes one, and goes with the
//! model it marked. A star not drawn as a planet doesn't show a
//! planet's model: the game shows nothing, a blank disc or a glassy ball.

use crate::emit::system::ENTITY_NAME_FLAG;
use crate::format::save::read::planet_entry::{
    PlanetEntry, named_entity, named_planet, star_refused,
};
use crate::format::save::write::bodies::planet_entry::{set_flag, write_quoted};
use crate::format::save::write::place;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{Form, check_text};
use crate::ops::{Edit, OpError, Plan, StarEdit};
use crate::projections::read;
use crate::session::Session;

pub(crate) fn plan_set(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    entity: Option<&str>,
) -> Result<Message, OpError> {
    if let Some(entity) = entity {
        check_text("errors.what.planet_model", entity, Form::Bare)?;
    }
    let PlanetEntry { node, src, system } = PlanetEntry::open(s, id)?;
    let class = read::text(&node, keys::PLANET_CLASS, src);
    if entity.is_some_and(|entity| s.star_classes().hides(&class, entity)) {
        return Err(star_refused(s, &node, src, id, StarEdit::Model));
    }
    let shown = |entity: &str| {
        let label = s.graph.names.model(entity);
        label.unwrap_or_else(|| entity.to_owned())
    };
    let held = read::scalar(&node, keys::ENTITY_NAME, src).map(str::to_owned);
    if held.as_deref() == entity {
        let unchanged = match entity {
            Some(entity) => {
                Message::new("errors.unchanged.planet_model").arg("model", shown(entity))
            }
            None => Message::new("errors.unchanged.no_planet_model"),
        };
        return Err(OpError::unchanged(
            unchanged.arg("body", named_entity(s, &node, src, id)),
        ));
    }

    let named = named_planet(s, id)?;
    let edit = plan.edit_planet(&s.doc, id, system)?;
    write_entity_name(edit, entity)?;
    let description = match entity {
        Some(entity) => Message::new("ops.gave_model").arg("model", shown(entity)),
        None => {
            set_flag(edit, ENTITY_NAME_FLAG, false)?;
            let old = held.as_deref().unwrap_or_default();
            Message::new("ops.took_model_off").arg("model", shown(old))
        }
    }
    .arg("body", named);
    Ok(description)
}

/// Makes the planet's `entity_name` read `name`: replaced where it is written, put after the
/// `entity=` line where it is not, and removed for `None`.
pub(crate) fn write_entity_name(edit: &mut Edit, name: Option<&str>) -> Result<(), OpError> {
    write_quoted(edit, &place::planet::ENTITY_NAME, name)
}
