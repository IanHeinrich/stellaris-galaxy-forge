//! Hyperlanes: the `add_hyperlane` statements that link two systems and the
//! `prevent_hyperlane` statements that bar the generator from linking them.

use std::collections::{BTreeMap, BTreeSet};

use super::{erase, index, lane_indent, matching, undirected};
use crate::cst::{self, Node};
use crate::emit::quoted;
use crate::format::scenario::emit::{hyperlane_stmt, prevent_hyperlane_stmt};
use crate::format::scenario::index::LaneStmt;
use crate::keys::scenario as keys;
use crate::message::Message;
use crate::ops::rules::lanes as lane_rules;
use crate::ops::rules::{named, refused_between, systems};
use crate::ops::{Emitted, LanePair, OpError, Plan, projected_lane};
use crate::session::Session;
use crate::views::DocumentKind;

pub(super) fn add_lane(
    plan: &mut Plan,
    s: &Session,
    a: u32,
    b: u32,
    bridge: bool,
) -> Result<Message, OpError> {
    emit_lanes(plan, s, &[LanePair { a, b, bridge }])?;
    Ok(Message::new("ops.added_scenario_lane")
        .arg("a", named(&s.graph, a))
        .arg("b", named(&s.graph, b)))
}

pub(super) fn add_lanes(
    plan: &mut Plan,
    s: &Session,
    from: u32,
    to: &[(u32, bool)],
) -> Result<Message, OpError> {
    if to.is_empty() {
        return Err(OpError::NoEntries);
    }
    let pairs: Vec<LanePair> = to
        .iter()
        .map(|&(b, bridge)| LanePair { a: from, b, bridge })
        .collect();
    emit_lanes(plan, s, &pairs)?;
    Ok(lane_rules::added_lanes(&s.graph, from, to))
}

pub(super) fn add_lane_pairs(
    plan: &mut Plan,
    s: &Session,
    pairs: &[LanePair],
) -> Result<Message, OpError> {
    if pairs.is_empty() {
        return Err(OpError::NoEntries);
    }
    emit_lanes(plan, s, pairs)?;
    Ok(Message::new("ops.added").arg("what", Message::new("counts.lane").count(pairs.len())))
}

/// Write each end of the hyperlane statement `stmt` that names a key of `renamed` as the id
/// it maps to, in place and quoted as it was.
pub(super) fn rename_ends(
    plan: &mut Plan,
    s: &Session,
    stmt: &LaneStmt,
    renamed: &BTreeMap<u32, u32>,
) -> Result<(), OpError> {
    let edit = plan.edit_statement(&s.doc, stmt.anchor, (stmt.from, stmt.to))?;
    let mut splices = Vec::new();
    for key in [keys::FROM, keys::TO] {
        let span = edit
            .entity()?
            .find(key, &edit.buf)
            .and_then(Node::scalar_span)
            .ok_or_else(|| edit.parse_error(0, format!("the lane has no {key}")))?;
        let text = edit.text(span);
        let Some(&new) = text
            .trim_matches('"')
            .parse::<u32>()
            .ok()
            .and_then(|id| renamed.get(&id))
        else {
            continue;
        };
        let written = match text.starts_with('"') {
            true => quoted(&new.to_string()),
            false => new.to_string(),
        };
        splices.push((span, written));
    }
    for (span, written) in splices {
        edit.replace_span(span, written);
    }
    Ok(())
}

/// One `add_hyperlane` statement per pair, refusing a pair the graph already links and a
/// bridge, which a scenario has no way to write.
fn emit_lanes(plan: &mut Plan, s: &Session, pairs: &[LanePair]) -> Result<(), OpError> {
    let mut seen = BTreeSet::new();
    for lane in pairs {
        if lane.bridge {
            return Err(OpError::Unsupported {
                op: Message::new("errors.doing.bridge_lane"),
                kind: DocumentKind::Scenario,
            });
        }
        lane_rules::check_new_lane(&s.graph, lane.a, lane.b)?;
        if !seen.insert(undirected(lane.a, lane.b)) {
            return Err(OpError::DuplicateLane(lane.a, lane.b));
        }
    }
    let scenario = index(&s.doc);
    let indent = lane_indent(&s.doc, scenario);
    let eol = cst::eol_at(s.doc.original(), scenario.insert_at);
    for lane in pairs {
        plan.emit(
            Emitted::Lane(lane.a, lane.b),
            scenario.insert_at,
            cst::with_eol(&hyperlane_stmt(&indent, lane.a, lane.b), eol),
        );
    }
    Ok(())
}

pub(super) fn remove_lane(
    plan: &mut Plan,
    s: &Session,
    a: u32,
    b: u32,
) -> Result<Message, OpError> {
    for id in [a, b] {
        if !s.graph.systems.contains_key(&id) {
            return Err(OpError::UnknownSystem(id));
        }
    }
    let erased = erase_lanes(plan, s, &[(a, b)])?;
    Ok(Message::new("ops.removed_scenario_lane")
        .arg("a", named(&s.graph, a))
        .arg("b", named(&s.graph, b))
        .arg("statements", Message::new("counts.statement").count(erased)))
}

pub(super) fn remove_lanes(
    plan: &mut Plan,
    s: &Session,
    from: u32,
    to: &[u32],
) -> Result<Message, OpError> {
    let pairs: Vec<(u32, u32)> = to.iter().map(|&other| (from, other)).collect();
    let erased = erase_lanes(plan, s, &pairs)?;
    Ok(Message::new("ops.removed_statements")
        .arg("what", lane_rules::lanes_from(&s.graph, from, to))
        .arg("statements", Message::new("counts.statement").count(erased)))
}

pub(super) fn remove_lane_pairs(
    plan: &mut Plan,
    s: &Session,
    pairs: &[(u32, u32)],
) -> Result<Message, OpError> {
    let erased = erase_lanes(plan, s, pairs)?;
    Ok(Message::new("ops.removed_statements")
        .arg("what", Message::new("counts.lane").count(pairs.len()))
        .arg("statements", Message::new("counts.statement").count(erased)))
}

pub(super) fn isolate_one(plan: &mut Plan, s: &Session, id: u32) -> Result<Message, OpError> {
    let cut = lane_rules::decide_isolate(&s.graph, &[id])?;
    let erased = erase_lanes(plan, s, &ends(&cut))?;
    Ok(Message::new("ops.isolated_scenario_system")
        .arg("system", named(&s.graph, id))
        .arg("lanes", Message::new("counts.lane").count(cut.len()))
        .arg("statements", Message::new("counts.statement").count(erased)))
}

pub(super) fn isolate_many(plan: &mut Plan, s: &Session, ids: &[u32]) -> Result<Message, OpError> {
    let cut = lane_rules::decide_isolate(&s.graph, ids)?;
    let erased = erase_lanes(plan, s, &ends(&cut))?;
    let lanes = cut
        .iter()
        .filter(|&&(a, b, _)| a != b && s.graph.systems.contains_key(&b))
        .count();
    Ok(Message::new("ops.isolated_scenario_systems")
        .arg("systems", systems(ids.len()))
        .arg("lanes", Message::new("counts.lane").count(lanes))
        .arg("statements", Message::new("counts.statement").count(erased)))
}

/// Empty every `add_hyperlane` statement naming one of `pairs`, whichever way round and
/// however many times the file lists it. `prevent_hyperlane` is not a lane and stays.
/// Returns how many statements were emptied.
fn erase_lanes(plan: &mut Plan, s: &Session, pairs: &[(u32, u32)]) -> Result<usize, OpError> {
    lane_rules::decide_remove_pairs(&s.graph, pairs)?;
    let wanted: BTreeSet<(u32, u32)> = pairs.iter().map(|&(a, b)| undirected(a, b)).collect();
    let mut erased = 0;
    let ends = pairs.iter().map(|&(a, _)| a);
    for stmt in matching(&s.doc, ends, |l| {
        !l.prevent && wanted.contains(&undirected(l.from, l.to))
    }) {
        erase(plan, &s.doc, &stmt)?;
        erased += 1;
    }
    if erased == 0 {
        let (a, b) = pairs[0];
        return Err(lane_rules::no_such_lane(&s.graph, a, b));
    }
    Ok(erased)
}

fn ends(cut: &[(u32, u32, bool)]) -> Vec<(u32, u32)> {
    cut.iter().map(|&(a, b, _)| (a, b)).collect()
}

/// One `prevent_hyperlane` statement, refused when the file already prevents the pair and
/// when it links it: a file that both lays and forbids a lane leaves the generator
/// undefined, so the lane goes first.
pub(super) fn prevent_lane(
    plan: &mut Plan,
    s: &Session,
    a: u32,
    b: u32,
) -> Result<Message, OpError> {
    if a == b {
        return Err(OpError::SelfLane(named(&s.graph, a)));
    }
    for id in [a, b] {
        if !s.graph.systems.contains_key(&id) {
            return Err(OpError::UnknownSystem(id));
        }
    }
    if !prevented(s, a, b).is_empty() {
        return Err(refused_between(&s.graph, "errors.op.prevent_exists", a, b));
    }
    if projected_lane(&s.graph, a, b).is_some() {
        return Err(refused_between(&s.graph, "errors.op.prevent_linked", a, b));
    }
    let scenario = index(&s.doc);
    let indent = lane_indent(&s.doc, scenario);
    plan.emit(
        Emitted::Lane(a, b),
        scenario.insert_at,
        cst::with_eol(
            &prevent_hyperlane_stmt(&indent, a, b),
            cst::eol_at(s.doc.original(), scenario.insert_at),
        ),
    );
    Ok(Message::new("ops.prevented_lane")
        .arg("a", named(&s.graph, a))
        .arg("b", named(&s.graph, b)))
}

/// Empty every `prevent_hyperlane` statement naming the pair, whichever way round and
/// however many times the file lists it. `add_hyperlane` is not a prevention and stays.
pub(super) fn unprevent_lane(
    plan: &mut Plan,
    s: &Session,
    a: u32,
    b: u32,
) -> Result<Message, OpError> {
    let statements = prevented(s, a, b);
    if statements.is_empty() {
        return Err(refused_between(&s.graph, "errors.op.not_prevented", a, b));
    }
    for stmt in &statements {
        erase(plan, &s.doc, stmt)?;
    }
    Ok(Message::new("ops.unprevented_lane")
        .arg("a", named(&s.graph, a))
        .arg("b", named(&s.graph, b))
        .arg(
            "statements",
            Message::new("counts.statement").count(statements.len()),
        ))
}

fn prevented(s: &Session, a: u32, b: u32) -> Vec<LaneStmt> {
    let pair = undirected(a, b);
    matching(&s.doc, [a], |l| {
        l.prevent && undirected(l.from, l.to) == pair
    })
}
