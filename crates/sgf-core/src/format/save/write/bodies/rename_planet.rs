//! `RenameBody`: a save body's `name`, and the copy of it its moons hold as the
//! value of a `PARENT` variable. The game writes a moon's name as `SUBPLANET_NAME_FORMAT`
//! over its planet's whole name, so a moon of a renamed planet would still read the old
//! one. A moon whose copy already differs from its planet's name keeps it.

use std::collections::BTreeSet;

use crate::Span;
use crate::cst::Node;
use crate::document::Document;
use crate::emit::literal_name_value;
use crate::format::save::read::planet_entry::{PlanetEntry, named_entity, named_planet};
use crate::format::save::write::map::add_system::PARENT_VAR;
use crate::format::save::{planet_entity, planet_system};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::check_name;
use crate::ops::{OpError, Plan, StarEdit};
use crate::projections::name::{NameTemplate, variable_values};
use crate::projections::read;
use crate::session::Session;

/// A save planet's or moon's name, written as the game writes a name a player typed: `name={
/// key="<name>" literal=yes }`. Each moon, and each moon of a moon, whose name holds the body's old
/// name as the value of a `PARENT` variable, as `SUBPLANET_NAME_FORMAT` names a moon after its
/// planet, holds the new one there. A moon holding something else there keeps it.
pub(crate) fn plan_rename(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    name: &str,
) -> Result<Message, OpError> {
    check_name(name)?;
    let PlanetEntry { node, src, system } = PlanetEntry::open_unless_star(s, id, StarEdit::Rename)?;
    let moons = read::ids(&node, keys::MOONS, src);

    let edit = plan.edit_planet(&s.doc, id, system)?;
    let entity = edit.entity()?;
    let named = entity
        .find(keys::NAME, &edit.buf)
        .ok_or_else(|| edit.parse_error(entity.span().start, "the planet has no name"))?;
    let value = named.value_span();
    let old = NameTemplate::parse(named, &edit.buf);
    let written = literal_name_value(&edit.indent(value.start), name);
    if written == edit.text(value).as_bytes() {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.planet_name")
                .arg("body", named_entity(&node, src, id))
                .arg("name", name),
        ));
    }
    edit.replace_span(value, written);

    rename_copies(plan, &s.doc, id, moons, &old, name)?;
    Ok(Message::new("ops.renamed")
        .arg("old", named_planet(s, id)?)
        .arg("new", name))
}

/// Write the name `new` for every copy of `old` the moons of planet `id` hold, and their moons.
fn rename_copies(
    plan: &mut Plan,
    doc: &Document,
    id: u32,
    moons: Vec<u32>,
    old: &NameTemplate,
    new: &str,
) -> Result<(), OpError> {
    let mut seen = BTreeSet::from([id]);
    let mut queue = moons;
    while let Some(moon) = queue.pop() {
        if !seen.insert(moon) {
            continue;
        }
        let (node, src) = match planet_entity(doc, moon) {
            Ok(found) => found,
            // The game leaves a removed moon's id in its planet's `moons`.
            Err(OpError::UnknownPlanet(_)) => continue,
            Err(e) => return Err(e),
        };
        let system = planet_system(&node, src, moon)?;
        queue.extend(read::ids(&node, keys::MOONS, src));
        let edit = plan.edit_planet(doc, moon, system)?;
        let mut copies = Vec::new();
        if let Some(name) = edit.entity()?.find(keys::NAME, &edit.buf) {
            parent_copies(name, &edit.buf, old, &mut copies);
        }
        for span in copies {
            let text = literal_name_value(&edit.indent(span.start), new);
            edit.replace_span(span, text);
        }
    }
    Ok(())
}

/// The value of every `PARENT` variable inside `name`, at any depth, that is `old`.
fn parent_copies(name: &Node, src: &[u8], old: &NameTemplate, out: &mut Vec<Span>) {
    let copies = variable_values(name, src, &[PARENT_VAR], &|value| {
        NameTemplate::parse(value, src) == *old
    });
    out.extend(copies.into_iter().map(Node::value_span));
}
