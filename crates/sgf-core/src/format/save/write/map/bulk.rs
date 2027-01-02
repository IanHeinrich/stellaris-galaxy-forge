//! Bulk ops over several systems or lanes at once: `MoveSystems`, `AddLanePairs`,
//! `RemoveLanePairs`, `IsolateSystems`, `NormaliseLaneLengths`.
//!
//! An entity's splices must not overlap, so the pairs of an op are grouped per system
//! before any text is planned: one insertion per entity, one removal per entity, and
//! each undirected lane's lengths rewritten once.

use std::collections::{BTreeMap, BTreeSet};

use crate::format::save::write::map::lanes::{
    insert_entries, length_form, moved_length, new_lane, pairs, remove_entries, wayline_note,
};
use crate::format::save::write::map::move_system::splice_coordinate;
use crate::format::save::write::map::nebula::plan_membership;
use crate::message::Message;
use crate::ops::rules::lanes::{
    Touching, check_length, decide_isolate, decide_remove_pairs, no_such_lane, touching_lanes,
    undirected,
};
use crate::ops::rules::nebula::describe_membership;
use crate::ops::rules::systems::{check_place_known, decide_moves};
use crate::ops::rules::{each_once, refused_between, systems, with_clauses};
use crate::ops::{LanePair, Op, OpError, Plan, Subject, SystemMove, replace_lengths};
use crate::projections::galaxy::{SystemNode, lane_length};
use crate::session::Session;

/// Plan together the `MoveSystems` that `ops` opens with and the `MoveNebula`s behind it, as a
/// turned selection is written. A system one nebula passes on the way to another keeps its cloud.
pub(crate) fn plan_turn(
    plan: &mut Plan,
    s: &Session,
    ops: &[Op],
) -> Result<Option<(usize, Message)>, OpError> {
    let [Op::MoveSystems { moves }, rest @ ..] = ops else {
        return Ok(None);
    };
    let nebulae: Vec<(usize, f64, f64)> = rest
        .iter()
        .map_while(|op| match *op {
            Op::MoveNebula { index, x, y } => Some((index, x, y)),
            _ => None,
        })
        .collect();
    if nebulae.is_empty() {
        return Ok(None);
    }
    let description = plan_move_many(plan, s, moves, &nebulae)?;
    Ok(Some((1 + nebulae.len(), description)))
}

/// Move each system of `moves`, and each of `nebulae` to its new centre with them.
pub(crate) fn plan_move_many(
    plan: &mut Plan,
    s: &Session,
    moves: &[SystemMove],
    nebulae: &[(usize, f64, f64)],
) -> Result<Message, OpError> {
    // On its own, a system whose place can't be read is given one.
    if moves.len() > 1 {
        for moved in moves {
            check_place_known(&s.graph, moved.system)?;
        }
    }
    let updated = move_systems(plan, s, moves)?;
    let membership = plan_membership(plan, s, moves, nebulae)?;
    let updated = Message::new("ops.clause.updated")
        .arg("what", Message::new("counts.lane_length").count(updated));
    Ok(with_clauses(
        Message::new("ops.moved").arg("what", systems(moves.len())),
        std::iter::once(updated).chain(describe_membership(&s.graph, &membership, true)),
    ))
}

/// Rewrite each system's coordinate and the length of every lane touching one of them that
/// leads to a system whose place is known. Returns the number of lengths rewritten.
pub(crate) fn move_systems(
    plan: &mut Plan,
    s: &Session,
    moves: &[SystemMove],
) -> Result<usize, OpError> {
    decide_moves(&s.graph, moves)?;
    let destination: BTreeMap<u32, (f64, f64)> =
        moves.iter().map(|m| (m.system, (m.x, m.y))).collect();
    for m in moves {
        splice_coordinate(plan.edit(&s.doc, m.system)?, m.x, m.y)?;
    }

    let position = |id: u32| {
        let system = s
            .graph
            .systems
            .get(&id)
            .filter(|system| system.knows_place());
        let moved = destination.get(&id).copied();
        moved.or_else(|| system.map(SystemNode::position))
    };
    let mut updated = 0;
    for (a, b, _) in touching_lanes(&s.graph, moves.iter().map(|m| m.system)) {
        if a == b {
            continue;
        }
        if let (Some(at), Some(to)) = (position(a), position(b)) {
            updated += rewrite_lengths(plan, s, a, b, moved_length(at, to))?;
        }
    }
    Ok(updated)
}

/// Rewrite the length of the lane between two systems `a` and `b` to `text` of the one it has, on
/// each end that has one that can be read. Returns how many entries were rewritten.
pub(crate) fn rewrite_lengths(
    plan: &mut Plan,
    s: &Session,
    a: u32,
    b: u32,
    text: impl Fn(&str) -> String + Copy,
) -> Result<usize, OpError> {
    let mut rewritten = 0;
    for (from, to) in [(a, b), (b, a)] {
        if !s.graph.systems[&from].unread.lengths.contains(&to) {
            rewritten += replace_lengths(plan.edit(&s.doc, from)?, to, text)?;
        }
    }
    Ok(rewritten)
}

pub(crate) fn plan_add_pairs(
    plan: &mut Plan,
    s: &Session,
    lanes: &[LanePair],
) -> Result<Message, OpError> {
    if lanes.is_empty() {
        return Err(OpError::NoEntries);
    }
    let mut seen = BTreeSet::new();
    let mut entries: BTreeMap<u32, Vec<(u32, u32, bool)>> = BTreeMap::new();
    for lane in lanes {
        let length = new_lane(&s.graph, lane.a, lane.b)?;
        if !seen.insert(undirected(lane.a, lane.b)) {
            return Err(OpError::DuplicateLane(lane.a, lane.b));
        }
        entries
            .entry(lane.a)
            .or_default()
            .push((lane.b, length, lane.bridge));
        entries
            .entry(lane.b)
            .or_default()
            .push((lane.a, length, lane.bridge));
    }
    for (id, entries) in &entries {
        insert_entries(plan.edit(&s.doc, *id)?, entries)?;
    }
    Ok(Message::new("ops.added").arg("what", Message::new("counts.lane").count(lanes.len())))
}

pub(crate) fn plan_remove_pairs(
    plan: &mut Plan,
    s: &Session,
    lanes: &[(u32, u32)],
) -> Result<Message, OpError> {
    decide_remove_pairs(&s.graph, lanes)?;
    remove_grouped(plan, s, lanes.iter().copied())?;
    Ok(with_clauses(
        Message::new("ops.removed").arg("what", Message::new("counts.lane").count(lanes.len())),
        wayline_note(&s.graph, lanes),
    ))
}

pub(crate) fn plan_isolate_many(
    plan: &mut Plan,
    s: &Session,
    ids: &[u32],
) -> Result<Message, OpError> {
    let (lanes, _) = isolate(plan, s, ids)?;
    let cut = pairs(&lanes);
    let joined = lanes
        .iter()
        .filter(|&&(a, b, _)| a != b && s.graph.systems.contains_key(&b))
        .count();
    Ok(with_clauses(
        Message::new("ops.isolated").arg("what", systems(ids.len())),
        std::iter::once(
            Message::new("ops.clause.removed")
                .arg("what", Message::new("counts.lane").count(joined)),
        )
        .chain(wayline_note(&s.graph, &cut)),
    ))
}

/// Delete every lane touching one of `ids`, on both ends. Returns those lanes in
/// projection order and how many entries were deleted.
pub(crate) fn isolate(
    plan: &mut Plan,
    s: &Session,
    ids: &[u32],
) -> Result<(Vec<Touching>, usize), OpError> {
    let lanes = decide_isolate(&s.graph, ids)?;
    let removed = remove_grouped(plan, s, lanes.iter().map(|&(a, b, _)| (a, b)))?;
    Ok((lanes, removed))
}

/// Rewrite the length of the lane between two systems `a` and `b` on both ends. Returns how
/// many entries were rewritten.
pub(crate) fn set_length(
    plan: &mut Plan,
    s: &Session,
    a: u32,
    b: u32,
    length: f64,
) -> Result<usize, OpError> {
    check_length(length)?;
    rewrite_lengths(plan, s, a, b, length_form(length))
}

/// Rewrite every stale lane touching one of `systems` to `floor(distance)`, on both ends.
pub(crate) fn plan_normalise_lengths(
    plan: &mut Plan,
    s: &Session,
    systems: &[u32],
) -> Result<Message, OpError> {
    each_once(systems, |&id| id)?;
    if let Some(&id) = systems.iter().find(|id| !s.graph.systems.contains_key(id)) {
        return Err(OpError::UnknownSystem(id));
    }
    let mut normalised = 0;
    for (a, b, _) in touching_lanes(&s.graph, systems.iter().copied()) {
        let Some(there) = s.graph.systems.get(&b).filter(|_| a != b) else {
            continue;
        };
        check_place_known(&s.graph, a)?;
        check_place_known(&s.graph, b)?;
        check_lengths_read(s, a, b)?;
        // A lane whose ends disagree has no one length to compare.
        let Ok(old) = agreed_length(s, a, b) else {
            continue;
        };
        let length = lane_length(s.graph.systems[&a].position(), there.position());
        if old != length {
            set_length(plan, s, a, b, length)?;
            normalised += 1;
        }
    }
    if normalised == 0 {
        return Err(OpError::AlreadyNormal);
    }
    Ok(Message::new("ops.normalised")
        .arg("what", Message::new("counts.lane_length").count(normalised)))
}

/// Refuse lane `a`-`b` when an end of it has a length that can't be read.
fn check_lengths_read(s: &Session, a: u32, b: u32) -> Result<(), OpError> {
    for (from, to) in [(a, b), (b, a)] {
        let system = s.graph.systems.get(&from);
        if system.is_some_and(|system| system.unread.lengths.contains(&to)) {
            let reason = format!("no length of its lane to {to} can be read");
            return Err(Subject::System(from).parse_error(0, reason));
        }
    }
    Ok(())
}

/// The one length every entry of lane `a`-`b` holds, on both ends; refused when the entries
/// disagree or one can't be read.
pub(crate) fn agreed_length(s: &Session, a: u32, b: u32) -> Result<f64, OpError> {
    check_lengths_read(s, a, b)?;
    let entries = |x: u32, y: u32| {
        s.graph
            .systems
            .get(&x)
            .into_iter()
            .flat_map(|system| &system.lanes)
            .filter(move |lane| lane.to == y)
            .map(|lane| lane.length)
    };
    let mut lengths = entries(a, b).chain(entries(b, a));
    let first = lengths.next().ok_or_else(|| no_such_lane(&s.graph, a, b))?;
    match lengths.all(|length| length == first) {
        true => Ok(first),
        false => Err(refused_between(
            &s.graph,
            "errors.op.lane_ends_disagree",
            a,
            b,
        )),
    }
}

/// Delete the entries of each lane on both ends, one removal per system. Returns how
/// many entries were deleted.
fn remove_grouped(
    plan: &mut Plan,
    s: &Session,
    lanes: impl Iterator<Item = (u32, u32)>,
) -> Result<usize, OpError> {
    let mut targets: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for (a, b) in lanes {
        targets.entry(a).or_default().push(b);
        if b != a {
            targets.entry(b).or_default().push(a);
        }
    }
    let mut removed = 0;
    for (id, targets) in &targets {
        if s.graph.systems.contains_key(id) {
            removed += remove_entries(plan.edit(&s.doc, *id)?, targets)?;
        }
    }
    Ok(removed)
}
