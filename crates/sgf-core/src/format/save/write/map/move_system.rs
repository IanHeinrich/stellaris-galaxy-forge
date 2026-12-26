//! `MoveSystem`: rewrite a system's coordinate and the `length` of every lane on both
//! ends, preserving the integer or decimal form each entry already has, and keep the
//! nebula membership lists in step with the new position.

use crate::emit::coord;
use crate::format::save::write::map::bulk::rewrite_lengths;
use crate::format::save::write::map::lanes::moved_length;
use crate::format::save::write::map::nebula::plan_membership;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::nebula::describe_membership;
use crate::ops::rules::systems::decide_move;
use crate::ops::rules::with_clauses;
use crate::ops::{Edit, OpError, Plan, SystemMove};
use crate::session::Session;

pub(crate) fn plan(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    x: f64,
    y: f64,
) -> Result<Message, OpError> {
    let moved = decide_move(&s.graph, id, x, y)?;
    let system = &s.graph.systems[&id];

    let mut neighbours: Vec<u32> = Vec::new();
    for lane in &system.lanes {
        let other = s.graph.systems.get(&lane.to);
        let placed = other.is_some_and(|other| other.knows_place());
        if lane.to != id && placed && !neighbours.contains(&lane.to) {
            neighbours.push(lane.to);
        }
    }

    splice_coordinate(plan.edit(&s.doc, id)?, x, y)?;

    let mut updated = 0;
    for &n in &neighbours {
        let other = &s.graph.systems[&n];
        let text = moved_length((x, y), (other.x, other.y));
        updated += rewrite_lengths(plan, s, id, n, text)?;
    }
    let membership = plan_membership(plan, s, &[SystemMove { system: id, x, y }])?;
    let updated = Message::new("ops.clause.updated_lane_lengths").count(updated);
    Ok(with_clauses(
        moved.describe(),
        std::iter::once(updated).chain(describe_membership(&s.graph, &membership, false)),
    ))
}

/// Rewrite `coordinate.x` and `coordinate.y` of the entity.
pub(crate) fn splice_coordinate(edit: &mut Edit, x: f64, y: f64) -> Result<(), OpError> {
    edit.set_scalar(&[keys::COORDINATE, keys::X], coord(x))?;
    edit.set_scalar(&[keys::COORDINATE, keys::Y], coord(y))
}
