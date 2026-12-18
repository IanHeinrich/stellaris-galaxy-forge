//! Lane ops: `AddLane`, `AddLanes`, `RemoveLane`, `RemoveLanes`, `SetLaneLength`,
//! `NormaliseLaneLength`, `IsolateSystem`.
//!
//! Inserted text copies the indentation of the lines it lands next to; removed
//! entries take their single-space separator line with them, and a `hyperlane`
//! block left empty is removed whole, as the game omits it.

use std::collections::BTreeMap;

use crate::Span;
use crate::cst::Node;
use crate::emit::{coord, hyperlane_block, lane_entry};
use crate::format::save::write::bulk;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::lanes as rules;
use crate::ops::rules::{named, with_clauses};
use crate::ops::{Edit, LaneLength, Op, OpError, Plan, Planned};
use crate::projections::galaxy::bypass_between;
use crate::projections::galaxy::{GalaxyGraph, lane_length};
use crate::session::Session;

pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    a: u32,
    b: u32,
    bridge: bool,
) -> Result<Planned, OpError> {
    let length = rules::check_new_lane(&s.graph, a, b)?;
    insert_entries(plan.edit(&s.doc, a)?, &[(b, length, bridge)])?;
    insert_entries(plan.edit(&s.doc, b)?, &[(a, length, bridge)])?;
    Ok(Planned {
        description: match bridge {
            true => Message::new("ops.added_bridge_lane"),
            false => Message::new("ops.added_lane"),
        }
        .arg("a", named(&s.graph, a))
        .arg("b", named(&s.graph, b))
        .arg("length", length.to_string()),
        inverse: Op::RemoveLane { a, b },
    })
}

pub(crate) fn plan_add_many(
    plan: &mut Plan,
    s: &Session,
    from: u32,
    to: &[(u32, bool)],
) -> Result<Planned, OpError> {
    if to.is_empty() {
        return Err(OpError::NoEntries);
    }
    let mut entries = Vec::with_capacity(to.len());
    for (i, &(other, bridge)) in to.iter().enumerate() {
        if to[..i].iter().any(|&(seen, _)| seen == other) {
            return Err(OpError::LaneExists(from, other));
        }
        let length = rules::check_new_lane(&s.graph, from, other)?;
        entries.push((other, length, bridge));
        insert_entries(plan.edit(&s.doc, other)?, &[(from, length, bridge)])?;
    }
    insert_entries(plan.edit(&s.doc, from)?, &entries)?;
    Ok(rules::added_lanes(&s.graph, from, to))
}

pub(crate) fn plan_remove(
    plan: &mut Plan,
    s: &Session,
    a: u32,
    b: u32,
) -> Result<Planned, OpError> {
    let restore = rules::decide_remove_pairs(&s.graph, &[(a, b)])?;
    let bridge = restore.first().ok_or(OpError::NoSuchLane(a, b))?.bridge;
    let mut removed = remove_entries(plan.edit(&s.doc, a)?, &[b])?;
    if b != a {
        removed += remove_entries(plan.edit(&s.doc, b)?, &[a])?;
    }
    Ok(Planned {
        description: with_clauses(
            Message::new("ops.removed_lane")
                .arg("a", named(&s.graph, a))
                .arg("b", named(&s.graph, b))
                .arg("entries", Message::new("counts.entry").count(removed)),
            wayline_note(&s.graph, &[(a, b)]),
        ),
        inverse: Op::AddLane { a, b, bridge },
    })
}

pub(crate) fn plan_remove_many(
    plan: &mut Plan,
    s: &Session,
    from: u32,
    to: &[u32],
) -> Result<Planned, OpError> {
    let pairs: Vec<(u32, u32)> = to.iter().map(|&other| (from, other)).collect();
    let restore = rules::decide_remove_pairs(&s.graph, &pairs)?;
    let mut removed = remove_entries(plan.edit(&s.doc, from)?, to)?;
    for &other in to {
        if other != from && s.graph.systems.contains_key(&other) {
            removed += remove_entries(plan.edit(&s.doc, other)?, &[from])?;
        }
    }
    Ok(Planned {
        description: with_clauses(
            Message::new("ops.removed_entries")
                .arg("what", rules::lanes_from(&s.graph, from, to))
                .arg("entries", Message::new("counts.entry").count(removed)),
            wayline_note(&s.graph, &pairs),
        ),
        inverse: Op::AddLanes {
            from,
            to: restore
                .iter()
                .filter(|l| l.b != from)
                .map(|l| (l.b, l.bridge))
                .collect(),
        },
    })
}

pub(crate) fn plan_set_length(
    plan: &mut Plan,
    s: &Session,
    a: u32,
    b: u32,
    length: f64,
) -> Result<Planned, OpError> {
    let (old, updated) = set_one_length(plan, s, a, b, length)?;
    Ok(Planned {
        description: Message::new("ops.set_lane_length")
            .arg("a", named(&s.graph, a))
            .arg("b", named(&s.graph, b))
            .arg("old", coord(old))
            .arg("new", coord(length))
            .arg("entries", Message::new("counts.entry").count(updated)),
        inverse: Op::SetLaneLength { a, b, length: old },
    })
}

pub(crate) fn plan_normalise_length(
    plan: &mut Plan,
    s: &Session,
    a: u32,
    b: u32,
) -> Result<Planned, OpError> {
    if a == b {
        return Err(OpError::SelfLane(a));
    }
    let sa = s.graph.systems.get(&a).ok_or(OpError::UnknownSystem(a))?;
    let sb = s.graph.systems.get(&b).ok_or(OpError::UnknownSystem(b))?;
    let length = lane_length(sa.position(), sb.position());
    let old = bulk::agreed_length(s, a, b)?;
    rules::check_length(length)?;
    if old == length {
        return Err(OpError::AlreadyNormal);
    }
    let (old, updated) = set_one_length(plan, s, a, b, length)?;
    Ok(Planned {
        description: Message::new("ops.normalised_lane_length")
            .arg("a", named(&s.graph, a))
            .arg("b", named(&s.graph, b))
            .arg("old", coord(old))
            .arg("new", coord(length))
            .arg("entries", Message::new("counts.entry").count(updated)),
        inverse: Op::SetLaneLength { a, b, length: old },
    })
}

/// [`bulk::set_lengths`] for one lane: its old length and how many entries it rewrote.
fn set_one_length(
    plan: &mut Plan,
    s: &Session,
    a: u32,
    b: u32,
    length: f64,
) -> Result<(f64, usize), OpError> {
    let (restore, updated) = bulk::set_lengths(plan, s, &[LaneLength { a, b, length }])?;
    Ok((restore[0].length, updated))
}

pub(crate) fn plan_isolate(plan: &mut Plan, s: &Session, id: u32) -> Result<Planned, OpError> {
    let (lanes, removed) = bulk::isolate(plan, s, &[id])?;
    let restore: Vec<(u32, bool)> = lanes
        .iter()
        .filter(|&&(_, to, _)| to != id && s.graph.systems.contains_key(&to))
        .map(|&(_, to, bridge)| (to, bridge))
        .collect();
    Ok(Planned {
        description: with_clauses(
            Message::new("ops.isolated_system")
                .arg("system", named(&s.graph, id))
                .arg("lanes", Message::new("counts.lane").count(lanes.len()))
                .arg("entries", Message::new("counts.entry").count(removed)),
            wayline_note(&s.graph, &pairs(&lanes)),
        ),
        inverse: Op::AddLanes {
            from: id,
            to: restore,
        },
    })
}

/// What a removal's description ends with when it cuts a lane the galaxy currently runs
/// a wayline over and nothing else joins the pair: the game derives a wayline from the
/// connection alone, so removing the last connection ends the wayline.
pub(crate) fn wayline_note(graph: &GalaxyGraph, removed: &[(u32, u32)]) -> Option<Message> {
    let cuts = removed.iter().any(|&(a, b)| {
        graph
            .waylines
            .iter()
            .any(|w| (w.a, w.b) == (a.min(b), a.max(b)))
            && !bypass_between(graph, a, b)
    });
    cuts.then(|| Message::new("ops.clause.wayline_ends"))
}

/// The undirected ends of the lanes an isolate removed.
pub(crate) fn pairs(lanes: &[(u32, u32, bool)]) -> Vec<(u32, u32)> {
    lanes.iter().map(|&(a, b, _)| (a, b)).collect()
}

/// A length the caller set, written in the form of the entry it replaces: a decimal entry
/// stays decimal, and an integer one stays integer unless the length has a fraction.
pub(crate) fn length_form(length: f64) -> impl Fn(&str) -> String + Copy {
    move |existing: &str| match existing.contains('.') || length.fract() != 0.0 {
        true => coord(length),
        false => (length as u32).to_string(),
    }
}

/// The length a lane between `a` and `b` takes once one of them moves, in the form of the
/// entry it replaces: an event's decimal lane carries the exact distance, and the
/// generator's integer lane [`lane_length`].
pub(crate) fn moved_length(a: (f64, f64), b: (f64, f64)) -> impl Fn(&str) -> String + Copy {
    move |existing: &str| match existing.contains('.') {
        true => coord((a.0 - b.0).hypot(a.1 - b.1)),
        false => (lane_length(a, b) as u32).to_string(),
    }
}

/// Append `(to, length, bridge)` entries to the entity's `hyperlane` block, creating the
/// block after `star_class=` when the system has none.
pub(crate) fn insert_entries(edit: &mut Edit, entries: &[(u32, u32, bool)]) -> Result<(), OpError> {
    let (at, key_indent, in_block) = match edit.hyperlane()? {
        Some(block) => {
            edit.require_block_shape(block)?;
            let key = block.key.expect("found by key");
            let close = block.value_span().end - 1;
            (edit.line_start(close), edit.indent(key.start), true)
        }
        None => {
            let (at, indent) = new_block_at(edit)?;
            (at, indent, false)
        }
    };
    let mut entry_indent = key_indent.clone();
    entry_indent.push(b'\t');
    let mut text = Vec::new();
    for &(to, length, bridge) in entries {
        text.extend(lane_entry(&entry_indent, to, length, bridge));
    }
    if !in_block {
        text = hyperlane_block(&key_indent, &text);
    }
    edit.insert(at, text);
    Ok(())
}

/// Where a `hyperlane` block the system lacks goes, and the indentation of its key: after
/// `star_class=`, else last in the entity.
pub(crate) fn new_block_at(edit: &Edit) -> Result<(usize, Vec<u8>), OpError> {
    let entity = edit.entity()?;
    Ok(match entity.find(keys::STAR_CLASS, &edit.buf) {
        Some(star_class) => (
            edit.line_end(star_class.span().end),
            edit.indent(star_class.span().start),
        ),
        None => edit.before_close(entity),
    })
}

/// The `to` of every lane entry of `block` naming a key of `renamed`, with the id it takes.
pub(crate) fn retargets(
    edit: &Edit,
    block: &Node,
    renamed: &BTreeMap<u32, u32>,
) -> Result<Vec<(Span, u32)>, OpError> {
    let mut found = Vec::new();
    for entry in block.children() {
        let Some(&new) = edit.lane_to(entry).and_then(|to| renamed.get(&to)) else {
            continue;
        };
        let span = entry
            .find(keys::TO, &edit.buf)
            .and_then(Node::scalar_span)
            .ok_or_else(|| edit.parse_error(entry.span().start, "lane entry has no to"))?;
        found.push((span, new));
    }
    Ok(found)
}

/// Rewrite the `to` of every lane entry naming a key of `renamed` to the id it maps to.
pub(crate) fn retarget_entries(
    edit: &mut Edit,
    renamed: &BTreeMap<u32, u32>,
) -> Result<(), OpError> {
    let Some(block) = edit.hyperlane()? else {
        return Ok(());
    };
    for (span, new) in retargets(edit, block, renamed)? {
        edit.replace_span(span, new.to_string());
    }
    Ok(())
}

/// Delete every `hyperlane` entry whose `to` is one of `targets`, and the whole block when nothing
/// is left. Returns the number of entries removed.
pub(crate) fn remove_entries(edit: &mut Edit, targets: &[u32]) -> Result<usize, OpError> {
    let Some(block) = edit.hyperlane()? else {
        return Ok(0);
    };
    edit.require_block_shape(block)?;
    let mut removing = Vec::new();
    let mut remaining = 0;
    for entry in block.children() {
        if edit.lane_to(entry).is_some_and(|to| targets.contains(&to)) {
            removing.push(entry.span());
        } else {
            remaining += 1;
        }
    }
    let removed = removing.len();
    if removed > 0 && remaining == 0 {
        removing = vec![block.span()];
    }
    for span in removing {
        edit.bytes().remove_lines(span);
    }
    Ok(removed)
}
