//! A save planet's entity as a planet op opens it, and the parts of it several ops write:
//! the flag bits of `binary_flags`, `moon_of` and the `moons` list.

use crate::Span;
use crate::cst::Node;
use crate::document::Document;
use crate::emit::quoted;
use crate::emit::system::ANY_FLAG;
use crate::entity::facts::planet::{self, BodyRole};
use crate::format::save::marks::BinaryFlagsBefore;
use crate::format::save::read_spec::bodies;
use crate::format::save::write::bodies::Stored;
use crate::format::save::write::id_list::{Emptied, items, statement, unlist};
use crate::format::save::write::place::{self, Place, insert_key};
use crate::format::save::{planet_entity, planet_system};
use crate::keys;
use crate::message::Message;
use crate::message::MessageArg;
use crate::ops::rules::{BodyWord, named_as, named_body};
use crate::ops::{Edit, OpError, StarEdit};
use crate::projections::galaxy::StarClasses;
use crate::projections::read;
use crate::session::Session;

/// A planet's entity as it stands now, and the system it stands in.
pub(crate) struct PlanetEntry<'s> {
    pub node: Node,
    pub src: &'s [u8],
    pub system: u32,
}

impl<'s> PlanetEntry<'s> {
    /// Planet `id`'s entity, refused when the save has no such planet or it names no system.
    pub fn open(s: &'s Session, id: u32) -> Result<Self, OpError> {
        let (node, src) = planet_entity(&s.doc, id)?;
        let system = planet_system(&node, src, id)?;
        Ok(Self { node, src, system })
    }

    /// Planet `id`'s entity as [`Self::open`] reads it, refused with `edit` when the body is
    /// a star.
    pub fn open_unless_star(s: &'s Session, id: u32, edit: StarEdit) -> Result<Self, OpError> {
        let entry = Self::open(s, id)?;
        let primary = bodies(&s.doc, entry.system)?.first() == Some(&id);
        if is_star(role(
            &s.doc,
            &entry.node,
            entry.src,
            primary,
            s.star_classes(),
        )) {
            return Err(star_refused(&entry.node, entry.src, id, edit));
        }
        Ok(entry)
    }
}

/// What a description calls body `id`: [`named_body`] over the name the save holds, or
/// [`named_as`] a star for a star, whose name is often its system's.
pub(crate) fn named_planet(s: &Session, id: u32) -> Result<Message, OpError> {
    let PlanetEntry { node, src, system } = PlanetEntry::open(s, id)?;
    let primary = bodies(&s.doc, system)?.first() == Some(&id);
    let name = read::name(&node, src);
    Ok(
        match is_star(role(&s.doc, &node, src, primary, s.star_classes())) {
            true => named_as(BodyWord::Star, &name, id),
            false => named_body(&name, id),
        },
    )
}

/// What a description calls the body whose entity is `node`: [`named_body`] over its name.
pub(crate) fn named_entity(node: &Node, src: &[u8], id: u32) -> Message {
    named_body(&read::name(node, src), id)
}

/// The refusal of `edit` on star `id`, whose entity is `node`.
pub(crate) fn star_refused(node: &Node, src: &[u8], id: u32, edit: StarEdit) -> OpError {
    OpError::StarRefused {
        body: id,
        name: named_entity(node, src, id),
        edit,
    }
}

/// [`named_planet`] for a body of kind `kind` ("moon Lachium I a #2448").
pub(crate) fn named_planet_as(doc: &Document, kind: BodyWord, id: u32) -> Result<Message, OpError> {
    let (node, src) = planet_entity(doc, id)?;
    Ok(named_as(kind, &read::name(&node, src), id))
}

/// What the body whose entity is `node` is in its system, `primary` saying whether the
/// system lists it first.
pub(crate) fn role(
    doc: &Document,
    node: &Node,
    src: &[u8],
    primary: bool,
    stars: &StarClasses,
) -> BodyRole {
    planet::read(doc, node, src).role(primary, stars)
}

/// Whether `role` is a star's: the system's primary or another star.
pub(crate) fn is_star(role: BodyRole) -> bool {
    matches!(role, BodyRole::Primary | BodyRole::Star)
}

/// Whether body `id` of the system whose bodies are `stored` is a star: the system's primary,
/// the first of `stored`, or another star.
pub(crate) fn body_is_star(s: &Session, stored: &[Stored], id: u32) -> Result<bool, OpError> {
    let primary = stored.first().is_some_and(|b| b.body.id == id);
    let (node, src) = planet_entity(&s.doc, id)?;
    Ok(is_star(role(&s.doc, &node, src, primary, s.star_classes())))
}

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
