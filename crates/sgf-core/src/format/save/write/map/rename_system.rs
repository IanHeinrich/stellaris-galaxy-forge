//! `RenameSystem`, for the systems [`super::add_system`] wrote since the file was
//! opened: the name in the system's entry, and in its star's, planets' and moons', which
//! carry it as the text of their `NAME` or `PARENT` variable, or as the whole name of a
//! star named by its class. A body with a fixed name of its own keeps it. The old name goes
//! back to the pool of unused star or black hole names as [`super::remove_system`]
//! returns one, and the new one leaves its pool as an add takes one.

use crate::Span;
use crate::cst::Node;
use crate::emit::{literal_line, quoted};
use crate::format::save::read_spec::bodies;
use crate::format::save::write::map::add_system::{NAME_VAR, PARENT_VAR};
use crate::format::save::write::map::nebula::written_literal;
use crate::format::save::write::map::remove_system::check_added;
use crate::format::save::write::name_pool::{self, SYSTEM_POOLS};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{check_name, named};
use crate::ops::{Edit, OpError, Plan};
use crate::projections::name::{NameTemplate, variable_values};
use crate::session::Session;

/// The variables a body's name carries its system's name in.
const SYSTEM_VARS: [&str; 2] = [NAME_VAR, PARENT_VAR];

pub(crate) fn plan_rename(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    name: &str,
) -> Result<Message, OpError> {
    check_added(s, id)?;
    check_name(name)?;
    let system = s.graph.systems.get(&id).ok_or(OpError::UnknownSystem(id))?;
    let old = system.name.clone();
    if old.key == name {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.system_name").arg("system", named(&s.graph, id)),
        ));
    }
    rename_entries(plan, s, id, &old, name)?;
    swap_name(plan, s, id, &old.key, name)?;
    Ok(Message::new("ops.renamed")
        .arg("old", named(&s.graph, id))
        .arg("new", name))
}

/// Write `new` for the name `old` in system `id`'s name and in each of its bodies' names. A name
/// as typed stays one, unless `new` is a localisation key.
fn rename_entries(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    old: &NameTemplate,
    new: &str,
) -> Result<(), OpError> {
    let literal = old.literal && written_literal(new);
    write_system_name(plan.edit(&s.doc, id)?, new, literal)?;
    for (i, planet) in bodies(&s.doc, id)?.into_iter().enumerate() {
        let edit = plan.edit_planet(&s.doc, planet, id)?;
        let mut held = Vec::new();
        if let Some(name) = edit.entity()?.find(keys::NAME, &edit.buf) {
            if i == 0 && stands_for(name, &edit.buf, old) {
                held.extend(NameSpans::of(name, &edit.buf));
            }
            let within = variable_values(name, &edit.buf, &SYSTEM_VARS, &|value| {
                stands_for(value, &edit.buf, old) && NameSpans::of(value, &edit.buf).is_some()
            });
            held.extend(
                within
                    .into_iter()
                    .filter_map(|name| NameSpans::of(name, &edit.buf)),
            );
        }
        for name in held {
            name.write(edit, new, literal);
        }
    }
    Ok(())
}

/// Write `name` as the name in the system entry of `edit`, as typed when `literal`.
pub(crate) fn write_system_name(edit: &mut Edit, name: &str, literal: bool) -> Result<(), OpError> {
    edit.scalar(&[keys::NAME, keys::KEY])?;
    let held = edit
        .entity()?
        .find(keys::NAME, &edit.buf)
        .and_then(|name| NameSpans::of(name, &edit.buf));
    if let Some(held) = held {
        held.write(edit, name, literal);
    }
    Ok(())
}

/// Whether `name` is `old` alone, as a star named by its class holds its system's name and
/// as a planet's `PARENT` and a moon's planet's hold it.
fn stands_for(name: &Node, src: &[u8], old: &NameTemplate) -> bool {
    name.find(keys::VARIABLES, src).is_none()
        && name.find(keys::LITERAL, src).is_some() == old.literal
        && name
            .find(keys::KEY, src)
            .and_then(|key| key.text(src))
            .is_some_and(|key| key == old.key)
}

/// Where a `{ key="…" literal=yes }` name holds its key, and its `literal` when it has one.
#[derive(Clone, Copy)]
struct NameSpans {
    key: Span,
    literal: Option<Span>,
}

impl NameSpans {
    fn of(name: &Node, src: &[u8]) -> Option<Self> {
        Some(Self {
            key: name.find(keys::KEY, src)?.scalar_span()?,
            literal: name.find(keys::LITERAL, src).map(Node::span),
        })
    }

    fn write(self, edit: &mut Edit, name: &str, literal: bool) {
        edit.replace_span(self.key, quoted(name));
        match (literal, self.literal) {
            (true, None) => {
                let indent = edit.indent(self.key.start);
                edit.insert(edit.line_end(self.key.end), literal_line(&indent));
            }
            (false, Some(line)) => edit.bytes().remove_statement(line),
            (true, Some(_)) | (false, None) => {}
        }
    }
}

/// Put `old` back in the pool of unused star or black hole names system `id`'s add took
/// it from when no other added system holds it, and take `new` out of whichever pool
/// holds it.
pub(crate) fn swap_name(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    old: &str,
    new: &str,
) -> Result<(), OpError> {
    let staying = name_pool::holders(s, old, &[id]);
    name_pool::swap(plan, &s.doc, SYSTEM_POOLS, (old, new), staying)
}
