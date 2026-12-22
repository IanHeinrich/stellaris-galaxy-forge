//! A save system's star: `star_class` in its `galactic_object` entity and the
//! `planet_class` of each star body in `planets.planet`, whose own landscape goes with its
//! old class. Which bodies are stars and what they become is the caller's to say from the
//! install; only what differs is rewritten.

use std::collections::BTreeSet;

use crate::emit::quoted;
use crate::format::save::galaxy::bodies::planet_ids;
use crate::format::save::write::planet_entry::write_class;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::named;
use crate::ops::rules::{Form, check_text};
use crate::ops::{Op, OpError, Plan, Planned, StarBody};
use crate::projections::read;
use crate::session::Session;

pub(crate) fn plan_set(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    class: &str,
    bodies: &[StarBody],
) -> Result<Planned, OpError> {
    if !s.graph.systems.contains_key(&id) {
        return Err(OpError::UnknownSystem(id));
    }
    check_text("errors.what.star_class", class, Form::Bare)?;
    if bodies.is_empty() {
        return Err(OpError::NoStarBodies);
    }
    let edit = plan.edit(&s.doc, id)?;
    let entity = edit.entity()?;
    let listed = planet_ids(entity, &edit.buf);
    let old_class = read::text(entity, keys::STAR_CLASS, &edit.buf);
    let mut seen = BTreeSet::new();
    for body in bodies {
        if !seen.insert(body.body) {
            return Err(OpError::DuplicatePlanet(body.body));
        }
        if !listed.contains(&body.body) {
            return Err(OpError::NotABody {
                body: body.body,
                system: id,
            });
        }
        let on_body = |error| OpError::OnBody {
            body: body.body,
            error: Box::new(error),
        };
        check_text("errors.what.planet_class", &body.class, Form::Bare).map_err(on_body)?;
        if let Some(picture) = &body.picture {
            check_text("errors.what.landscape", picture, Form::Bare).map_err(on_body)?;
        }
    }
    if old_class != class {
        edit.set_scalar(&[keys::STAR_CLASS], quoted(class))?;
    }

    let mut old_bodies = Vec::with_capacity(bodies.len());
    for body in bodies {
        let edit = plan.edit_planet(&s.doc, body.body, id)?;
        let entity = edit.entity()?;
        let old = read::text(entity, keys::PLANET_CLASS, &edit.buf);
        let mut picture = None;
        if old != body.class {
            picture = read::scalar(entity, keys::PICTURE, &edit.buf).map(str::to_owned);
            write_class(edit, &body.class, body.picture.as_deref())?;
        }
        old_bodies.push(StarBody {
            body: body.body,
            class: old,
            picture,
        });
    }
    let unchanged = old_bodies
        .iter()
        .zip(bodies)
        .all(|(o, n)| o.class == n.class);
    if old_class == class && unchanged {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.star_class")
                .arg("system", id.to_string())
                .arg("class", old_class),
        ));
    }
    Ok(Planned {
        description: Message::new("ops.set_star_class")
            .arg("system", named(&s.graph, id))
            .arg("old", &old_class)
            .arg("new", class),
        inverse: Op::SetStarClass {
            system: id,
            class: old_class,
            bodies: old_bodies,
        },
    })
}
