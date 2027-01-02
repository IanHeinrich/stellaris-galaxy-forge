//! A save system's star: `star_class` in its `galactic_object` entity and the
//! `planet_class` of each star body in `planets.planet`, whose own model and landscape go with
//! its old class. Which bodies are stars and what they become is the caller's to say from the
//! install; only what differs is rewritten.

use std::collections::BTreeSet;

use crate::emit::quoted;
use crate::format::save::galaxy::bodies::planet_ids;
use crate::format::save::read::planet_entry::label_planet;
use crate::format::save::write::bodies::planet_entry::write_class;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{Form, changed_types, check_text, named, type_name};
use crate::ops::{OpError, Plan, StarBody};
use crate::projections::read;
use crate::session::Session;

pub(crate) fn plan_set(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    class: &str,
    bodies: &[StarBody],
) -> Result<Message, OpError> {
    if !s.graph.systems.contains_key(&id) {
        return Err(OpError::UnknownSystem(id));
    }
    check_text("errors.what.star_class", class, Form::Bare)?;
    if bodies.is_empty() {
        return Err(OpError::refused(Message::new("errors.op.no_star_bodies")));
    }
    let edit = plan.edit(&s.doc, id)?;
    let entity = edit.entity()?;
    let listed = planet_ids(entity, &edit.buf);
    let old_class = read::text(entity, keys::STAR_CLASS, &edit.buf);
    let mut seen = BTreeSet::new();
    for body in bodies {
        if !seen.insert(body.body) {
            return Err(OpError::refused(
                Message::new("errors.op.duplicate_planet").arg("body", body.body.to_string()),
            ));
        }
        if !listed.contains(&body.body) {
            return Err(OpError::NotABody {
                body: body.body,
                system: id,
            });
        }
        let on_body = |error: OpError| {
            OpError::refused(
                Message::new("errors.op.on_body")
                    .arg("body", label_planet(s, body.body))
                    .arg("error", error.message()),
            )
        };
        check_text("errors.what.planet_class", &body.class, Form::Bare).map_err(on_body)?;
    }
    if old_class != class {
        edit.set_scalar(&[keys::STAR_CLASS], quoted(class))?;
    }

    let mut changed = old_class != class;
    for body in bodies {
        let edit = plan.edit_planet(&s.doc, body.body, id)?;
        let entity = edit.entity()?;
        if read::text(entity, keys::PLANET_CLASS, &edit.buf) != body.class {
            write_class(edit, &body.class, None)?;
            changed = true;
        }
    }
    if !changed {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.star_class")
                .arg("system", named(&s.graph, id))
                .arg("class", type_name(&s.graph.names, &old_class)),
        ));
    }
    let (old, new) = changed_types(&s.graph.names, &old_class, class);
    Ok(Message::new("ops.set_star_class")
        .arg("system", named(&s.graph, id))
        .arg("old", old)
        .arg("new", new))
}
