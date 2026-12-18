//! `RenameSystem`, for the systems [`super::add_system`] wrote since the file was
//! opened: the name in the system's entry, and in its star's, planets' and moons', which
//! carry it as the text of their `NAME` or `PARENT` variable, or as the whole name of a
//! star named by its class. A body with a fixed name of its own keeps it. The old name goes
//! back to the pool of unused star or black hole names as [`super::remove_system`]
//! returns one, and the new one leaves its pool as an add takes one.

use crate::Span;
use crate::cst::Node;
use crate::emit::quoted;
use crate::format::save::read_spec::bodies;
use crate::format::save::write::add_system::{NAME_VAR, PARENT_VAR};
use crate::format::save::write::name_pool::{self, SYSTEM_POOLS};
use crate::format::save::write::remove_system::check_added;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{check_name, named};
use crate::ops::{Op, OpError, Plan, Planned};
use crate::projections::name::variable_values;
use crate::session::Session;

/// The variables a body's name carries its system's name in.
const SYSTEM_VARS: [&str; 2] = [NAME_VAR, PARENT_VAR];

pub(crate) fn plan_rename(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    name: &str,
) -> Result<Planned, OpError> {
    check_added(s, id)?;
    check_name(name)?;
    let system = s.graph.systems.get(&id).ok_or(OpError::UnknownSystem(id))?;
    let old = system.name.key.clone();
    if old == name {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.system_name")
                .arg("system", id.to_string())
                .arg("name", old),
        ));
    }
    rename_entries(plan, s, id, &old, name)?;
    swap_name(plan, s, id, &old, name)?;
    Ok(Planned {
        description: Message::new("ops.renamed")
            .arg("old", named(&s.graph, id))
            .arg("new", name),
        inverse: Op::RenameSystem {
            system: id,
            name: old,
        },
    })
}

/// Write `new` for `old` in system `id`'s name and in each of its bodies' names.
fn rename_entries(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    old: &str,
    new: &str,
) -> Result<(), OpError> {
    plan.edit(&s.doc, id)?
        .set_scalar(&[keys::NAME, keys::KEY], quoted(new))?;
    for (i, planet) in bodies(&s.doc, id)?.into_iter().enumerate() {
        let edit = plan.edit_planet(&s.doc, planet, id)?;
        let mut splices = Vec::new();
        if let Some(name) = edit.entity()?.find(keys::NAME, &edit.buf) {
            if i == 0 {
                splices.extend(plain_name(name, &edit.buf, old));
            }
            system_names(name, &edit.buf, old, &mut splices);
        }
        for span in splices {
            edit.replace_span(span, quoted(new));
        }
    }
    Ok(())
}

/// The `key` of `name` when it is `old` alone, as a star named by its class holds it.
fn plain_name(name: &Node, src: &[u8], old: &str) -> Option<Span> {
    if name.find(keys::LITERAL, src).is_some() || name.find(keys::VARIABLES, src).is_some() {
        return None;
    }
    let key = name.find(keys::KEY, src)?;
    if key.scalar_str(src) != Some(old) {
        return None;
    }
    key.scalar_span()
}

/// The `key` of every name inside `name` that stands for the system as `old`: a plain
/// name that is the value of a `NAME` or `PARENT` variable, at any depth, as a moon names
/// its planet and the planet its system.
fn system_names(name: &Node, src: &[u8], old: &str, out: &mut Vec<Span>) {
    let key = |value: &Node| value.find(keys::KEY, src).and_then(Node::scalar_span);
    let names = variable_values(name, src, &SYSTEM_VARS, &|value| {
        let plain =
            value.find(keys::LITERAL, src).is_none() && value.find(keys::VARIABLES, src).is_none();
        let named = value
            .find(keys::KEY, src)
            .and_then(|key| key.scalar_str(src));
        plain && key(value).is_some() && named == Some(old)
    });
    out.extend(names.into_iter().filter_map(key));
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
