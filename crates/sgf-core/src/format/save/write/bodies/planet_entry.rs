//! The parts of a save planet's entity several ops write: the flag bits of
//! `binary_flags`, `moon_of` and the `moons` list.

use crate::emit::quoted;
use crate::emit::system::ANY_FLAG;
use crate::format::save::marks::BinaryFlagsBefore;
use crate::format::save::write::id_list::{insert_sorted, unlist};
use crate::format::save::write::lists;
use crate::format::save::write::place::{self, Place, write_key};
use crate::keys;
use crate::message::Message;
use crate::message::MessageArg;
use crate::ops::{Edit, OpError};
use crate::projections::read;

/// Write `moon_of`, before `moons` or `planet_orbitals` when the body has none, or take it
/// out for a planet.
pub(crate) fn set_moon_of(edit: &mut Edit, parent: Option<u32>) -> Result<(), OpError> {
    let parent = parent.map(|parent| parent.to_string());
    write_key(edit, &[], &place::planet::MOON_OF, parent.as_deref())
}

/// Make the body's `place.key` read `"value"`: replaced where it is written, put where
/// `place` says where it is not, and removed for `None`.
pub(crate) fn write_quoted(
    edit: &mut Edit,
    place: &Place,
    value: Option<&str>,
) -> Result<(), OpError> {
    write_key(edit, &[], place, value.map(quoted).as_deref())
}

/// Make the body's class `class`, with that class's own landscape, and its own model where
/// `model` names no other.
pub(crate) fn write_class(
    edit: &mut Edit,
    class: &str,
    model: Option<&str>,
) -> Result<(), OpError> {
    edit.set_scalar(&[keys::PLANET_CLASS], quoted(class))?;
    write_quoted(edit, &place::planet::PICTURE, None)?;
    write_quoted(edit, &place::planet::ENTITY_NAME, model)
}

/// Set or clear `flag` in the body's `binary_flags`, writing the statement before
/// `entity_planet_class`, else `coordinate`, when the body has none and taking it out when
/// only the bit set beside any other is left.
pub(crate) fn set_flag(edit: &mut Edit, flag: u32, on: bool) -> Result<(), OpError> {
    let entity = edit.entity()?;
    let old = read::scalar_u32(entity, keys::BINARY_FLAGS, &edit.buf);
    let new = if on {
        old.unwrap_or(0) | flag | ANY_FLAG
    } else {
        old.unwrap_or(0) & !flag
    };
    if old == Some(new) || (old.is_none() && !on) {
        return Ok(());
    }
    let left = (new & !ANY_FLAG != 0).then(|| new.to_string());
    write_key(edit, &[], &place::planet::BINARY_FLAGS, left.as_deref())
}

/// Write the body's `binary_flags` back as they stood `before` an edit.
pub(crate) fn put_flags_back(edit: &mut Edit, before: BinaryFlagsBefore) -> Result<(), OpError> {
    let held = match before {
        BinaryFlagsBefore::Held { value } => Some(value.to_string()),
        BinaryFlagsBefore::Absent => None,
    };
    write_key(edit, &[], &place::planet::BINARY_FLAGS, held.as_deref())
}

/// Put `id` in the planet's `moons` in ascending order, writing the list before
/// `planet_orbitals` when the planet has none.
pub(crate) fn list_moon(edit: &mut Edit, id: u32) -> Result<(), OpError> {
    insert_sorted(edit, &lists::planet::MOONS, &[id])
}

/// Take `id` out of the planet's `moons`, and the list with it when nothing else is left.
pub(crate) fn unlist_moon(edit: &mut Edit, id: u32) -> Result<(), OpError> {
    unlist(edit, &lists::planet::MOONS, &[id]).map(drop)
}

/// " and its moon", " and its 3 moons", or nothing, after the planet an op takes.
pub(crate) fn and_its_moons(subject: MessageArg, moons: usize) -> MessageArg {
    match moons {
        0 => subject,
        n => Message::new("ops.and_its_moons")
            .arg("subject", subject)
            .count(n)
            .into(),
    }
}
