//! `MoveSystem`: what `MoveSystems` writes for one system, described by where it stood and
//! where it went.

use crate::emit::coord;
use crate::format::save::write::map::bulk::move_systems;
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
    let moves = [SystemMove { system: id, x, y }];
    let updated = move_systems(plan, s, &moves)?;
    let membership = plan_membership(plan, s, &moves, &[])?;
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
