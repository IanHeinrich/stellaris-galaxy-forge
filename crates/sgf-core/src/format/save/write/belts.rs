//! `AddBelt`, `RemoveBelt`, `SetBeltRadius`, `SetBeltKind` and
//! `SetInnerRadius`: a save system's `asteroid_belts` and its `inner_radius`. A belt
//! reaches its radius, so one added or moved past the system's reach grows the inner radius
//! as a body does.

use crate::cst::Node;
use crate::emit::system::{belt_entry, belts_block};
use crate::emit::{coord, inline, quoted};
use crate::format::save::write::bodies;
use crate::format::save::write::place::{self, insert_key};
use crate::keys;
use crate::message::Message;
use crate::number;
use crate::ops::rules::bodies::check_radius;
use crate::ops::rules::named;
use crate::ops::rules::{Form, check_text};
use crate::ops::{Edit, Op, OpError, Plan, Planned};
use crate::projections::geometry::system_reach;
use crate::projections::read;
use crate::session::Session;

pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    kind: &str,
    radius: f64,
) -> Result<Planned, OpError> {
    check_radius(radius, "errors.what.belt_inner_radius")?;
    check_text("errors.what.belt_type", kind, Form::Bare)?;
    let before = bodies::frame_bodies(s, system)?;
    let edit = plan.edit(&s.doc, system)?;
    let entity = edit.entity()?;
    let block = entity.find(keys::ASTEROID_BELTS, &edit.buf);
    let index = block.map_or(0, |block| entries(block).len());
    match block {
        Some(block) => {
            let entries = entries(block);
            let sibling = entries.first().ok_or_else(|| {
                edit.parse_error(block.span().start, "asteroid_belts has no belts")
            })?;
            let indent = edit.indent(sibling.span().start);
            let at = edit.line_start(block.value_span().end - 1);
            edit.insert(at, belt_entry(&indent, kind, radius));
        }
        None => {
            let text = |indent: &[u8]| inline(indent, &belts_block(indent, &[(kind, radius)]));
            insert_key(edit, &[], &place::system::ASTEROID_BELTS, text)?;
        }
    }
    let description = Message::new("ops.added_belt")
        .arg("kind", kind)
        .arg("radius", number(radius))
        .arg("system", named(&s.graph, system));
    let inverse = Op::RemoveBelt { system, index };
    bodies::grow(plan, s, system, &before, radius, description, inverse)
}

pub(crate) fn plan_remove(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    index: usize,
) -> Result<Planned, OpError> {
    let edit = plan.edit(&s.doc, system)?;
    let entity = edit.entity()?;
    let block = entity
        .find(keys::ASTEROID_BELTS, &edit.buf)
        .ok_or(OpError::UnknownBelt { system, index })?;
    let list = entries(block);
    let entry = *list
        .get(index)
        .ok_or(OpError::UnknownBelt { system, index })?;
    let kind = read::text(entry, keys::TYPE, &edit.buf);
    let radius: f64 = read::required(entry, keys::INNER_RADIUS, &edit.buf)
        .map_err(|reason| edit.parse_error(entry.span().start, reason))?;
    let alone = list.len() == 1;
    let block_span = block.span();
    let entry_span = entry.span();
    if alone {
        edit.bytes().remove_lines(block_span);
    } else {
        edit.bytes().remove_lines(entry_span);
    }
    Ok(Planned {
        description: Message::new("ops.removed_belt")
            .arg("radius", number(radius))
            .arg("system", named(&s.graph, system)),
        inverse: Op::AddBelt {
            system,
            kind,
            radius,
        },
    })
}

pub(crate) fn plan_set_radius(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    index: usize,
    radius: f64,
) -> Result<Planned, OpError> {
    check_radius(radius, "errors.what.belt_inner_radius")?;
    let before = bodies::frame_bodies(s, system)?;
    let edit = plan.edit(&s.doc, system)?;
    let entity = edit.entity()?;
    let block = entity
        .find(keys::ASTEROID_BELTS, &edit.buf)
        .ok_or(OpError::UnknownBelt { system, index })?;
    let entry = *entries(block)
        .get(index)
        .ok_or(OpError::UnknownBelt { system, index })?;
    let span = entry
        .find(keys::INNER_RADIUS, &edit.buf)
        .and_then(Node::scalar_span)
        .ok_or_else(|| edit.parse_error(entry.span().start, "belt has no inner_radius"))?;
    let old_text = edit.text(span).to_owned();
    let old: f64 = old_text
        .parse()
        .map_err(|_| edit.parse_error(span.start, "inner_radius is not a number"))?;
    let new_text = coord(radius);
    if new_text == old_text {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.belt")
                .arg("index", index.to_string())
                .arg("system", system.to_string()),
        ));
    }
    edit.replace_span(span, new_text);
    let description = Message::new("ops.moved_belt")
        .arg("radius", number(old))
        .arg("system", named(&s.graph, system))
        .arg("to", number(radius));
    let inverse = Op::SetBeltRadius {
        system,
        index,
        radius: old,
    };
    bodies::grow(plan, s, system, &before, radius, description, inverse)
}

pub(crate) fn plan_set_kind(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    index: usize,
    kind: &str,
) -> Result<Planned, OpError> {
    check_text("errors.what.belt_type", kind, Form::Bare)?;
    let edit = plan.edit(&s.doc, system)?;
    let entity = edit.entity()?;
    let block = entity
        .find(keys::ASTEROID_BELTS, &edit.buf)
        .ok_or(OpError::UnknownBelt { system, index })?;
    let entry = *entries(block)
        .get(index)
        .ok_or(OpError::UnknownBelt { system, index })?;
    let span = entry
        .find(keys::TYPE, &edit.buf)
        .and_then(Node::scalar_span)
        .ok_or_else(|| edit.parse_error(entry.span().start, "belt has no type"))?;
    let old_text = edit.text(span).to_owned();
    let new_text = quoted(kind);
    if new_text == old_text {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.belt")
                .arg("index", index.to_string())
                .arg("system", system.to_string()),
        ));
    }
    let radius: f64 = read::required(entry, keys::INNER_RADIUS, &edit.buf)
        .map_err(|reason| edit.parse_error(entry.span().start, reason))?;
    let old_kind = read::text(entry, keys::TYPE, &edit.buf);
    edit.replace_span(span, new_text);
    Ok(Planned {
        description: Message::new("ops.set_belt_kind")
            .arg("radius", number(radius))
            .arg("system", named(&s.graph, system))
            .arg("old", &old_kind)
            .arg("new", kind),
        inverse: Op::SetBeltKind {
            system,
            index,
            kind: old_kind,
        },
    })
}

pub(crate) fn plan_inner_radius(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    radius: f64,
) -> Result<Planned, OpError> {
    check_radius(radius, "errors.what.system_inner_radius")?;
    let radii = s.radii();
    let frame = bodies::frame_bodies(s, system)?;
    let edit = plan.edit(&s.doc, system)?;
    let entity = edit.entity()?;
    let span = entity
        .find(keys::INNER_RADIUS, &edit.buf)
        .and_then(Node::scalar_span)
        .ok_or_else(|| edit.parse_error(entity.span().start, "the system has no inner_radius"))?;
    let old_text = edit.text(span).to_owned();
    let current: f64 = old_text
        .parse()
        .map_err(|_| edit.parse_error(span.start, "inner_radius is not a number"))?;
    let new_text = coord(radius);
    if new_text == old_text {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.inner_radius").arg("system", system.to_string()),
        ));
    }
    let least = radii.inner_floor(system_reach(&frame, &belt_radii(edit, entity)), current);
    if radius < least {
        return Err(OpError::InnerRadiusTooSmall { least });
    }
    let outer = entity.find(keys::OUTER_RADIUS, &edit.buf).is_some();
    edit.replace_span(span, new_text);
    if outer {
        edit.set_scalar(&[keys::OUTER_RADIUS], coord(radii.outer(radius)))?;
    }
    Ok(Planned {
        description: Message::new("ops.set_inner_radius")
            .arg("system", named(&s.graph, system))
            .arg("old", number(current))
            .arg("new", number(radius)),
        inverse: Op::SetInnerRadius {
            system,
            radius: current,
        },
    })
}

/// The radius of each of the system's belts that has one, in order.
pub(crate) fn belt_radii(edit: &Edit, entity: &Node) -> Vec<f64> {
    entity
        .find(keys::ASTEROID_BELTS, &edit.buf)
        .map(entries)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|entry| read::scalar_f64(entry, keys::INNER_RADIUS, &edit.buf))
        .collect()
}

/// The belt entries of the system's `asteroid_belts` block, in order.
fn entries(block: &Node) -> Vec<&Node> {
    block
        .children()
        .iter()
        .filter(|c| c.key.is_none())
        .collect()
}
