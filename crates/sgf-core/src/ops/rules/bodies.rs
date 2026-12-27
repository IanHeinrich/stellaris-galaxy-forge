//! Whether a body may move or take a new parent, and where it then stands, decided over a
//! save system's [`Body`] frame; the format then writes the points that changed. The
//! measuring is [`crate::projections::geometry`]'s.

use crate::message::Message;
use crate::ops::OpError;
use crate::ops::rules::{Form, check_text};
use crate::projections::geometry::{
    Body, STORED_ORBIT_SLACK, centre, descendants, drawn_radius, find, normalised, point,
};

/// Refuse a radius that is not a number above zero, `what` the key of the message naming
/// what it measures.
pub(crate) fn check_radius(radius: f64, what: &'static str) -> Result<(), OpError> {
    if !radius.is_finite() {
        return Err(OpError::NotFinite);
    }
    if radius <= 0.0 {
        return Err(OpError::refused(
            Message::new("errors.reason.radius_positive").arg("what", Message::new(what)),
        ));
    }
    Ok(())
}

/// Refuse a body's placement that is not a radius above zero at a finite angle.
pub(crate) fn check_placement(radius: f64, angle: f64) -> Result<(), OpError> {
    check_radius(radius, "errors.what.body_orbit")?;
    if !angle.is_finite() {
        return Err(OpError::NotFinite);
    }
    Ok(())
}

/// Body `id`, refused when the frame does not list it or it stands at the system's centre,
/// with no orbit about its parent to move along. `named` says what a refusal calls a body.
pub(crate) fn movable(
    bodies: &[Body],
    system: u32,
    id: u32,
    named: impl Fn(u32) -> Message,
) -> Result<&Body, OpError> {
    let body = find(bodies, id).ok_or(OpError::NotABody { body: id, system })?;
    let about = centre(bodies, body).unwrap_or((0.0, 0.0));
    if drawn_radius(body.at, about, Some(body.orbit)) <= STORED_ORBIT_SLACK {
        return Err(OpError::refused(
            Message::new("errors.op.at_centre").arg("body", named(id)),
        ));
    }
    Ok(body)
}

/// Refuse `parent` as body `id`'s new one: a body outside the frame, the body itself or one
/// of its moons, a body `is_moon` says holds the moon bit, a body at the system's centre,
/// or the parent it has. The primary orbits nothing, a body with moons may become a
/// planet of a `star` but not a moon, and only a star parent may be the primary. A body
/// whose parent stands at the centre already orbits the centre. `named` is as in
/// [`movable`].
pub(crate) fn check_parent(
    bodies: &[Body],
    system: u32,
    id: u32,
    parent: Option<u32>,
    star: bool,
    is_moon: impl Fn(u32) -> bool,
    named: impl Fn(u32) -> Message,
) -> Result<(), OpError> {
    let body = movable(bodies, system, id, &named)?;
    let is_primary = |id| bodies.first().is_some_and(|primary| primary.id == id);
    if is_primary(id) {
        return Err(OpError::refused(
            Message::new("errors.reason.primary_orbits_nothing").arg("body", named(id)),
        ));
    }
    if let Some(parent) = parent {
        let host = find(bodies, parent).ok_or(OpError::NotABody {
            body: parent,
            system,
        })?;
        let reason = if parent == id {
            Some("errors.reason.orbits_itself")
        } else if descendants(bodies, id).contains(&parent) {
            Some("errors.reason.orbits_own_moon")
        } else if host.parent.is_some() && is_moon(parent) {
            Some("errors.reason.orbits_a_moon")
        } else if !star && is_primary(parent) {
            Some("errors.reason.orbits_primary")
        } else if stands_at_centre(host) {
            Some("errors.reason.orbits_centre")
        } else {
            None
        };
        if let Some(reason) = reason {
            return Err(OpError::refused(
                Message::new(reason)
                    .arg("body", named(id))
                    .arg("parent", named(parent)),
            ));
        }
        if !star && bodies.iter().any(|b| b.parent == Some(id)) {
            return Err(OpError::refused(
                Message::new("errors.op.has_moons").arg("body", named(id)),
            ));
        }
    }
    let orbits_centre =
        |parent: Option<u32>| parent.is_none_or(|p| find(bodies, p).is_some_and(stands_at_centre));
    if body.parent == parent || (orbits_centre(body.parent) && orbits_centre(parent)) {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.parent").arg("body", named(id)),
        ));
    }
    Ok(())
}

fn stands_at_centre(body: &Body) -> bool {
    body.at.0.hypot(body.at.1) <= STORED_ORBIT_SLACK
}

/// The frame with body `id` a moon of `parent`, or a planet, `radius` from its new centre
/// at `angle` degrees, and every body under it moved by the same step. Its `orbit` becomes
/// the radius, unless it keeps its parent and the radius is the one it is drawn at, so a
/// move along its ring keeps the orbit the game stored. A moon whose parent the frame lacks
/// is refused. `named` is as in [`movable`].
pub(crate) fn placed(
    bodies: &[Body],
    id: u32,
    parent: Option<u32>,
    radius: f64,
    angle: f64,
    named: impl Fn(u32) -> Message,
) -> Result<Vec<Body>, OpError> {
    let body = *find(bodies, id).ok_or(OpError::UnknownPlanet(id))?;
    let centre = match parent {
        None => (0.0, 0.0),
        Some(parent) => {
            find(bodies, parent)
                .ok_or_else(|| {
                    OpError::refused(
                        Message::new("errors.op.parent_missing")
                            .arg("body", named(id))
                            .arg("parent", parent.to_string()),
                    )
                })?
                .at
        }
    };
    let drawn = drawn_radius(body.at, centre, Some(body.orbit));
    let along = parent == body.parent && (drawn - radius).abs() <= STORED_ORBIT_SLACK;
    let moved = Body {
        parent,
        orbit: if along { body.orbit } else { radius },
        ..body
    };
    let at = point(centre, radius, normalised(angle));
    let step = (at.0 - body.at.0, at.1 - body.at.1);
    let under = descendants(bodies, id);
    Ok(bodies
        .iter()
        .map(|b| match b.id {
            _ if b.id == id => Body { at, ..moved },
            other if under.contains(&other) => Body {
                at: (b.at.0 + step.0, b.at.1 + step.1),
                ..*b
            },
            _ => *b,
        })
        .collect())
}

/// A deposit type as the game names one: `d_minerals_3`.
pub(crate) fn check_deposit_kind(kind: &str) -> Result<(), OpError> {
    check_text("errors.what.deposit_type", kind, Form::Bare)
}
