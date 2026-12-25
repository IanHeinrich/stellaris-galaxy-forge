//! `MoveBody` and `SetBodyParent`: where a save planet or moon stands in its
//! system, and what it orbits.

use crate::cst::Node;
use crate::emit::coord;
use crate::emit::system::{MOON_FLAG, Orbiting};
use crate::entity::views::EntityKind;
use crate::format::save::added::{Table, rows};
use crate::format::save::read_spec::{bodies as listed, written_angle};
use crate::format::save::write::belts;
use crate::format::save::write::fleets::{
    carry_build_orders, docked, move_fleet, parked, starbases_at,
};
use crate::format::save::write::move_system::splice_coordinate;
use crate::format::save::write::orbital_lines::{carry_lines, system_lines};
use crate::format::save::write::planet_entry::{
    body_is_star, list_moon, named_planet, named_planet_as, set_flag, set_moon_of, unlist_moon,
};
use crate::format::save::write::remove_planet::check_segment_stays;
use crate::format::save::{planet_entity, planet_system};
use crate::keys;
use crate::message::Message;
use crate::number;
use crate::ops::rules::bodies::{check_parent, check_placement, movable, placed};
use crate::ops::rules::{BodyWord, listed as listing, named, with_clauses};
use crate::ops::{Edit, Op, OpError, Parent, ParseAt, Plan, Planned};
use crate::overlay::Anchor;
use crate::projections::geometry::{
    Body, centre, descendants, drawn_radius, moved_reach, normalised, system_reach,
};
use crate::projections::read;
use crate::session::Session;
/// A body of the system as its entry stands, with the text a move would rewrite.
pub(crate) struct Stored {
    pub(crate) body: Body,
    /// It holds the moon bit of `binary_flags`: a planet orbiting a star names it as
    /// `moon_of` without the bit.
    pub(crate) moon: bool,
    orbit: String,
    x: String,
    y: String,
}

impl Stored {
    /// Whether writing `body` would leave this entry's text as it is.
    fn holds(&self, body: &Body) -> bool {
        coord(body.orbit) == self.orbit && coord(body.at.0) == self.x && coord(body.at.1) == self.y
    }
}

/// The body's `orbit` becomes the radius, and every moon under it moves by the same step with its
/// own `orbit` kept. So does each fleet parked in orbit of a body that moves, one in the system's
/// `fleet_presence` whose `movement_manager` is `move_idle` and names the body, with its ships and
/// those docked at a starbase that moves; a fleet on its way stays. So does each `megastructures`
/// row tied to such a body, and each orbit line drawn about one. A line at the body's old orbit
/// takes its new one, unless another body shares the old or a line stands at the new. When the
/// body now reaches further than the system did, or outside its `inner_radius`, that radius grows
/// to the body's reach plus its margin.
pub(crate) fn plan_move(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    body: u32,
    radius: f64,
    angle: f64,
) -> Result<Planned, OpError> {
    let stored = frame_of(s, system, body, radius, angle)?;
    let before: Vec<Body> = stored.iter().map(|b| b.body).collect();
    let old = *movable(&before, system, body)?;
    let after = placed(&before, body, old.parent, radius, angle)?;
    let moved = find(&after, body);
    if stored.iter().any(|b| b.body.id == body && b.holds(moved)) {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.body_stands_there").arg("body", named_planet(s, body)?),
        ));
    }
    write_points(plan, s, system, &stored, &after, body)?;
    let carried = carry_lines(plan, &s.doc, [system, system], &before, &old, moved.orbit)?;
    let (from, inverse) = where_it_was(&before, &old);
    let label = label_of(&stored, body);
    let moved = Message::new("ops.moved_body_in_system")
        .arg("body", named_planet_as(&s.doc, label, body)?)
        .arg("from", from)
        .arg("radius", number(radius))
        .arg("angle", number(normalised(angle)));
    let (moved, with_moons) = carrying(s, &before, body, label, moved)?;
    let description = match (carried.is_empty(), with_moons) {
        (true, _) => moved,
        (false, false) => Message::new("ops.with_orbit_line").arg("edit", moved),
        (false, true) => Message::new("ops.and_orbit_line").arg("edit", moved),
    };
    let back = Op::MoveBody {
        system,
        body,
        radius: inverse.0,
        angle: inverse.1,
    };
    // A move back onto a shared orbit carries no line, so the lines it carried are put back
    // by id where they stood.
    let inverse = match carried.is_empty() {
        true => back,
        false => {
            let mut ops = vec![back];
            for stood in &carried {
                ops.push(Op::RemoveOrbitalLine {
                    system,
                    line: stood.line.id,
                });
                ops.push(Op::AddOrbitalLine {
                    system,
                    orbit: stood.line.orbit,
                    around: stood.line.around,
                    line: Some(stood.line.id),
                    coordinate: Some(stood.coordinate()),
                });
            }
            Op::Batch {
                description: Message::new("ops.undo_of").arg("edit", description.clone()),
                ops,
            }
        }
    };
    let reach = moved_reach(&after, body);
    grow(plan, s, system, &before, reach, description, inverse)
}

/// The body's `moon_of` and both parents' `moons` are written, and the moon bit of `binary_flags`
/// is set for a moon and cleared otherwise.
pub(crate) fn plan_parent(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    body: u32,
    parent: Parent,
    radius: f64,
    angle: f64,
) -> Result<Planned, OpError> {
    let stored = frame_of(s, system, body, radius, angle)?;
    let parent = parent.body();
    let primary = listed(&s.doc, system)?.first().copied();
    // A body orbiting the primary is a planet, so the primary is no star parent here.
    let star = match parent {
        Some(p) if Some(p) != primary => {
            stored.iter().any(|b| b.body.id == p) && body_is_star(s, &stored, p)?
        }
        _ => false,
    };
    let before: Vec<Body> = stored.iter().map(|b| b.body).collect();
    let is_moon = |id| stored.iter().any(|b| b.body.id == id && b.moon);
    check_parent(&before, system, body, parent, star, is_moon)?;
    let old = *find(&before, body);
    let after = placed(&before, body, parent, radius, angle)?;

    let edit = plan.edit_planet(&s.doc, body, system)?;
    set_moon_of(edit, parent)?;
    let orbiting = parent.map(|parent| Orbiting::new(parent, star));
    set_flag(edit, MOON_FLAG, Orbiting::moon_bit(orbiting))?;
    if let Some(old_parent) = old.parent.filter(|&p| before.iter().any(|b| b.id == p)) {
        unlist_moon(plan.edit_planet(&s.doc, old_parent, system)?, body)?;
    }
    if let Some(parent) = parent {
        list_moon(plan.edit_planet(&s.doc, parent, system)?, body)?;
    }
    write_points(plan, s, system, &stored, &after, body)?;

    let kind = kind_of(&stored, body);
    let made = match parent {
        Some(parent) if star => Message::new("ops.made_planet_of")
            .arg("parent", named_planet_as(&s.doc, BodyWord::Star, parent)?),
        Some(parent) => Message::new("ops.made_moon_of").arg("parent", named_planet(s, parent)?),
        None if kind == "moon" => Message::new("ops.made_planet"),
        None => Message::new("ops.made_planet_of_centre"),
    };
    let label = label_of(&stored, body);
    let made = made.arg("body", named_planet_as(&s.doc, label, body)?);
    let (description, _) = carrying(s, &before, body, label, made)?;
    let (_, (radius, angle)) = where_it_was(&before, &old);
    // A moon of a missing planet, or a planet of the star at the centre, gets that body back
    // as its parent: undo replays bytes, and this inverse is not one to apply.
    let inverse = Op::SetBodyParent {
        system,
        body,
        parent: old.parent.into(),
        radius,
        angle,
    };
    let reach = moved_reach(&after, body);
    grow(plan, s, system, &before, reach, description, inverse)
}

/// The system's bodies, once the version, the placement and the body's own system are
/// checked.
fn frame_of(
    s: &Session,
    system: u32,
    body: u32,
    radius: f64,
    angle: f64,
) -> Result<Vec<Stored>, OpError> {
    check_placement(radius, angle)?;
    let (node, src) = planet_entity(&s.doc, body)?;
    if planet_system(&node, src, body)? != system {
        return Err(OpError::NotABody { body, system });
    }
    check_segment_stays(&node, src, body)?;
    frame(s, system)
}

/// The system's bodies as their entries stand, for a caller with no one body of its own to
/// check, such as [`crate::format::save::write::belts::plan_inner_radius`].
pub(crate) fn frame(s: &Session, system: u32) -> Result<Vec<Stored>, OpError> {
    let mut frame = Vec::new();
    for id in listed(&s.doc, system)? {
        match planet_entity(&s.doc, id) {
            Ok((node, src)) => frame.push(stored(&node, src, id)?),
            Err(OpError::UnknownPlanet(_)) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(frame)
}

/// The system's bodies as their entries stand.
pub(crate) fn frame_bodies(s: &Session, system: u32) -> Result<Vec<Body>, OpError> {
    Ok(frame(s, system)?.into_iter().map(|b| b.body).collect())
}

fn stored(node: &Node, src: &[u8], id: u32) -> Result<Stored, OpError> {
    let parse_error = |reason: String| OpError::parse(ParseAt::Body(id), node.span().start, reason);
    let at = read::coordinate(node, src).map_err(parse_error)?;
    let orbit = read::required(node, keys::ORBIT, src).map_err(parse_error)?;
    let axis = |key| {
        node.find(keys::COORDINATE, src)
            .and_then(|c| read::scalar(c, key, src))
            .unwrap_or_default()
            .to_owned()
    };
    Ok(Stored {
        body: Body {
            id,
            parent: read::scalar_u32(node, keys::MOON_OF, src),
            at,
            orbit,
        },
        moon: read::scalar_u32(node, keys::BINARY_FLAGS, src).is_some_and(|f| f & MOON_FLAG != 0),
        orbit: read::text(node, keys::ORBIT, src),
        x: axis(keys::X),
        y: axis(keys::Y),
    })
}

/// "moon" for a body holding the moon bit, else "planet".
fn kind_of(stored: &[Stored], id: u32) -> &'static str {
    if stored.iter().any(|b| b.body.id == id && b.moon) {
        "moon"
    } else {
        "planet"
    }
}

/// How a description names body `id`: "moon" for a body holding the moon bit, "star" for one
/// that bodies without the bit orbit, else "planet".
fn label_of(stored: &[Stored], id: u32) -> BodyWord {
    if stored.iter().any(|b| b.body.id == id && b.moon) {
        BodyWord::Moon
    } else if stored.iter().any(|b| b.body.parent == Some(id) && !b.moon) {
        BodyWord::Star
    } else {
        BodyWord::Planet
    }
}

fn find(bodies: &[Body], id: u32) -> &Body {
    bodies
        .iter()
        .find(|b| b.id == id)
        .expect("a body the frame was checked to hold")
}

/// Write the point of every body `after` moves, and the orbit of body `id`, the one moved.
/// The fleets parked in orbit of a moved body, the `megastructures` rows tied to it and the
/// construction orders starting one at it move by its step.
fn write_points(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    stored: &[Stored],
    after: &[Body],
    id: u32,
) -> Result<(), OpError> {
    let mut moved = Vec::new();
    for (old, new) in stored.iter().zip(after) {
        if old.body == *new {
            continue;
        }
        let edit = plan.edit_planet(&s.doc, new.id, system)?;
        if new.id == id && new.orbit != old.body.orbit {
            edit.set_scalar(&[keys::ORBIT], coord(new.orbit))?;
        }
        splice_coordinate(edit, new.at.0, new.at.1)?;
        moved.push((old.body.at, *new));
    }
    let ids: Vec<u32> = moved.iter().map(|(_, new)| new.id).collect();
    let moved_to = |body| {
        moved
            .iter()
            .find(|(_, new)| new.id == body)
            .expect("a moved body")
    };
    let step_of = |body| {
        let (was, new) = moved_to(body);
        (new.at.0 - was.0, new.at.1 - was.1)
    };
    let mut fleets = parked(s, system, &ids)?;
    fleets.extend(docked(s, system, &starbases_at(s, system, &fleets)?)?);
    for (fleet, body) in fleets {
        move_fleet(plan, s, fleet, [system, system], Some(step_of(body)))?;
    }
    for (row, body) in tied_megastructures(s, system, &ids)? {
        let edit = plan.edit_record(&s.doc, row)?;
        let Ok((x, y)) = read::coordinate(edit.entity()?, &edit.buf) else {
            continue;
        };
        let step = step_of(body);
        splice_coordinate(edit, x + step.0, y + step.1)?;
    }
    for stood in system_lines(&s.doc, system)? {
        let Some(body) = stood.line.around.filter(|body| ids.contains(body)) else {
            continue;
        };
        let edit = plan.edit_record(&s.doc, stood.anchor)?;
        let Ok((x, y)) = read::coordinate(edit.entity()?, &edit.buf) else {
            continue;
        };
        let step = step_of(body);
        splice_coordinate(edit, x + step.0, y + step.1)?;
    }
    let steps: Vec<_> = ids.iter().map(|&body| (body, step_of(body))).collect();
    carry_build_orders(plan, s, [system, system], &steps)
}

/// The `megastructures` rows of system `system` tied to a body of `bodies` by their `planet`,
/// each with the body, the ones an op added included.
fn tied_megastructures(
    s: &Session,
    system: u32,
    bodies: &[u32],
) -> Result<Vec<(Anchor, u32)>, OpError> {
    Ok(rows(&s.doc, Table::Entity(EntityKind::Megastructure))?
        .into_iter()
        .filter_map(|row| {
            let body = read::scalar_u32(&row.node, keys::PLANET, row.src)?;
            (bodies.contains(&body) && read::origin(&row.node, row.src) == Some(system))
                .then_some((row.anchor, body))
        })
        .collect())
}

/// The body's orbit and angle about the point it orbits, as the description names them
/// and as a move back takes them. A moon whose parent the save lacks is measured from the
/// system's centre.
fn where_it_was(bodies: &[Body], body: &Body) -> (Message, (f64, f64)) {
    let (radius, angle) = match centre(bodies, body) {
        Some(c) => {
            let radius = drawn_radius(body.at, c, Some(body.orbit));
            (radius, written_angle(c, body.at, radius))
        }
        None => {
            let radius = drawn_radius(body.at, (0.0, 0.0), None);
            (radius, written_angle((0.0, 0.0), body.at, radius))
        }
    };
    let text = Message::new("ops.orbit_at")
        .arg("radius", number(radius))
        .arg("angle", number(angle));
    (text, (radius, angle))
}

/// `edit`, "with its moon Lachium I a #586", or for a star "with Lachium I #328 and Lachium II
/// #329", naming every body under `id` labelled `label` by name and id, or by id alone when
/// it has no name to show; `edit` alone when there is none. True when it names any.
fn carrying(
    s: &Session,
    bodies: &[Body],
    id: u32,
    label: BodyWord,
    edit: Message,
) -> Result<(Message, bool), OpError> {
    let mut under = Vec::new();
    for m in descendants(bodies, id) {
        let (node, src) = planet_entity(&s.doc, m)?;
        under.push(match read::name(&node, src).shown() {
            shown if shown.is_empty() => format!("#{m}"),
            shown => format!("{shown} #{m}"),
        });
    }
    let with = match (label, under.len()) {
        (BodyWord::Star, _) => "ops.with",
        (_, 1) => "ops.with_its_moon",
        _ => "ops.with_its_moons",
    };
    Ok(match listing(under) {
        None => (edit, false),
        Some(what) => (Message::new(with).arg("edit", edit).arg("what", what), true),
    })
}

/// Grow the system's `inner_radius` when something the op puts `reach` from the centre lies
/// outside it, or further out than any of the system's bodies, `before` as the op found them,
/// or belts, and return the description and inverse the op ends with.
pub(crate) fn grow(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    before: &[Body],
    reach: f64,
    description: Message,
    inverse: Op,
) -> Result<Planned, OpError> {
    let radii = s.radii();
    grow_by(
        plan,
        s,
        system,
        description,
        inverse,
        |edit, entity, current| {
            let reached = system_reach(before, &belts::belt_radii(edit, entity));
            radii.grown(reach, reached, current)
        },
    )
}

/// Grow the system's `inner_radius` only when something the op puts `reach` from the centre
/// lies past it, and return the description and inverse the op ends with.
pub(crate) fn grow_past(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    reach: f64,
    description: Message,
    inverse: Op,
) -> Result<Planned, OpError> {
    let radii = s.radii();
    grow_by(plan, s, system, description, inverse, |_, _, current| {
        (reach > current).then(|| radii.inner_about(reach))
    })
}

/// Set the system's `inner_radius`, and `outer_radius` past it, to what `rule` grows the
/// current inner radius to, when it grows it; the inverse then puts the old radius back too.
fn grow_by(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    description: Message,
    inverse: Op,
    rule: impl FnOnce(&Edit, &Node, f64) -> Option<f64>,
) -> Result<Planned, OpError> {
    let radii = s.radii();
    let edit = plan.edit(&s.doc, system)?;
    let entity = edit.entity()?;
    let Some(current) = read::scalar_f64(entity, keys::INNER_RADIUS, &edit.buf) else {
        return Ok(Planned {
            description,
            inverse,
        });
    };
    let Some(grown) = rule(edit, entity, current) else {
        return Ok(Planned {
            description,
            inverse,
        });
    };
    let outer = entity.find(keys::OUTER_RADIUS, &edit.buf).is_some();
    edit.set_scalar(&[keys::INNER_RADIUS], coord(grown))?;
    if outer {
        edit.set_scalar(&[keys::OUTER_RADIUS], coord(radii.outer(grown)))?;
    }
    let set = Message::new("ops.clause.set_inner_radius")
        .arg("system", named(&s.graph, system))
        .arg("old", number(current))
        .arg("new", number(grown));
    let description = with_clauses(description, [set]);
    let mut ops = match inverse {
        Op::Batch { ops, .. } => ops,
        op => vec![op],
    };
    ops.push(Op::SetInnerRadius {
        system,
        radius: current,
    });
    Ok(Planned {
        inverse: Op::Batch {
            description: Message::new("ops.undo_of").arg("edit", description.clone()),
            ops,
        },
        description,
    })
}
