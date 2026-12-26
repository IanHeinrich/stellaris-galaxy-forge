//! The parts of a save planet's entity several ops write: the flag bits of
//! `binary_flags`, `moon_of` and the `moons` list.

use crate::Span;
use crate::cst::Node;
use crate::emit::quoted;
use crate::emit::system::ANY_FLAG;
use crate::format::save::marks::BinaryFlagsBefore;
use crate::format::save::write::id_list::{Emptied, items, statement, unlist};
use crate::format::save::write::place::{self, Place, insert_key};
use crate::keys;
use crate::message::Message;
use crate::message::MessageArg;
use crate::ops::{Edit, OpError};
use crate::projections::read;

/// Write `moon_of`, before `moons` or `planet_orbitals` when the body has none, or take it
/// out for a planet.
pub(crate) fn set_moon_of(edit: &mut Edit, parent: Option<u32>) -> Result<(), OpError> {
    let existing = child(edit, &[keys::MOON_OF])?;
    match (parent, existing) {
        (Some(parent), Some(_)) => edit.set_scalar(&[keys::MOON_OF], parent.to_string())?,
        (Some(parent), None) => {
            let text = format!("{}={parent}", keys::MOON_OF);
            insert_key(edit, &[], &place::planet::MOON_OF, |_| text)?;
        }
        (None, Some(span)) => edit.bytes().remove_statement(span),
        (None, None) => {}
    }
    Ok(())
}

/// Make the body's `place.key` read `"value"`: replaced where it is written, put where
/// `place` says where it is not, and removed for `None`.
pub(crate) fn write_quoted(
    edit: &mut Edit,
    place: &Place,
    value: Option<&str>,
) -> Result<(), OpError> {
    match (child(edit, &[place.key])?, value) {
        (Some(span), None) => edit.bytes().remove_statement(span),
        (Some(_), Some(value)) => edit.set_scalar(&[place.key], quoted(value))?,
        (None, Some(value)) => {
            let text = format!("{}={}", place.key, quoted(value));
            insert_key(edit, &[], place, |_| text)?;
        }
        (None, None) => {}
    }
    Ok(())
}

/// Make the body's class `class`, with that class's own landscape.
pub(crate) fn write_class(edit: &mut Edit, class: &str) -> Result<(), OpError> {
    edit.set_scalar(&[keys::PLANET_CLASS], quoted(class))?;
    write_quoted(edit, &place::planet::PICTURE, None)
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
    match child(edit, &[keys::BINARY_FLAGS])? {
        Some(span) if new & !ANY_FLAG == 0 => edit.bytes().remove_statement(span),
        Some(_) => edit.set_scalar(&[keys::BINARY_FLAGS], new.to_string())?,
        None => {
            let text = format!("{}={new}", keys::BINARY_FLAGS);
            insert_key(edit, &[], &place::planet::BINARY_FLAGS, |_| text)?;
        }
    }
    Ok(())
}

/// Write the body's `binary_flags` back as they stood `before` an edit.
pub(crate) fn put_flags_back(edit: &mut Edit, before: BinaryFlagsBefore) -> Result<(), OpError> {
    match (before, child(edit, &[keys::BINARY_FLAGS])?) {
        (BinaryFlagsBefore::Held { value }, Some(_)) => {
            edit.set_scalar(&[keys::BINARY_FLAGS], value.to_string())
        }
        (BinaryFlagsBefore::Held { value }, None) => {
            let text = format!("{}={value}", keys::BINARY_FLAGS);
            insert_key(edit, &[], &place::planet::BINARY_FLAGS, |_| text)
        }
        (BinaryFlagsBefore::Absent, Some(span)) => {
            edit.bytes().remove_statement(span);
            Ok(())
        }
        (BinaryFlagsBefore::Absent, None) => Ok(()),
    }
}

/// Put `id` in the planet's `moons` in ascending order, writing the list before
/// `planet_orbitals` when the planet has none.
pub(crate) fn list_moon(edit: &mut Edit, id: u32) -> Result<(), OpError> {
    let entity = edit.entity()?;
    let Some(block) = entity.find(keys::MOONS, &edit.buf) else {
        let text = |indent: &[u8]| statement(indent, keys::MOONS, &[id]);
        return insert_key(edit, &[], &place::planet::MOONS, text);
    };
    if block.scalar_span().is_some() {
        return Err(edit.parse_error(block.span().start, "moons is not a block"));
    }
    let listed = items(edit, block);
    match (listed.iter().find(|(moon, _)| *moon > id), listed.last()) {
        (Some((_, next)), _) => edit.insert(next.start, format!("{id} ").into_bytes()),
        (None, Some((_, last))) => edit.insert(last.end, format!(" {id}").into_bytes()),
        (None, None) => {
            let span = block.span();
            let text = statement(&edit.indent(span.start), keys::MOONS, &[id]);
            edit.bytes().replace_statement(span, &text);
        }
    }
    Ok(())
}

/// Take `id` out of the planet's `moons`, and the list with it when nothing else is left.
pub(crate) fn unlist_moon(edit: &mut Edit, id: u32) -> Result<(), OpError> {
    unlist(edit, keys::MOONS, &[id], Emptied::Drop).map(drop)
}

/// The span of the entity's first child keyed by one of `keys`.
fn child(edit: &Edit, keys: &[&str]) -> Result<Option<Span>, OpError> {
    let entity = edit.entity()?;
    Ok(entity
        .children()
        .iter()
        .find(|c| c.key.is_some_and(|k| keys.contains(&edit.text(k))))
        .map(Node::span))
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
