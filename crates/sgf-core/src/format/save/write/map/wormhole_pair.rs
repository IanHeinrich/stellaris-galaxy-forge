//! `AddWormholePair` and `RemoveWormholePair`: a natural wormhole pair written
//! with only what the game does not fill in on load, and taken out whole.
//!
//! An add writes one `natural_wormholes` entry and one `bypasses` entry per end, each at
//! the slot past the highest its table has held this session, and lists each end in its system's
//! `natural_wormholes`. The game fills in the bypasses' connections and lock fields, the
//! systems' `bypasses` lists and each country's `usable_bypasses`. A removal erases all four
//! entries and takes their ids out of both systems' lists: a tombstone or any id left
//! behind shows a broken wormhole on the galaxy map.

use crate::emit::system::{WormholeEnd, natural_wormhole_entry, wormhole_bypass_entry};
use crate::format::save::added::row;
use crate::format::save::alloc::{TableEnd, next_id};
use crate::format::save::galaxy::bypasses::WORMHOLE;
use crate::format::save::galaxy::bypasses::{NaturalWormhole, natural_wormholes, shared_slots};
use crate::format::save::reference::WORMHOLE_BYPASS;
use crate::format::save::write::id_list::{append, unlist};
use crate::format::save::write::lists;
use crate::format::save::write::table_rows::Gone;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{named, refused_at, refused_between};
use crate::ops::{Emitted, Op, OpError, PairPoints, Plan, Subject};
use crate::projections::geometry::point;
use crate::session::Session;
use crate::validate::links::Table;

/// How far past its system's `inner_radius` the game puts a wormhole it spawns without a
/// random position: 0.9 to 1.9 in the samples.
const PAST_INNER_RADIUS: f64 = 1.0;
/// The angles the game puts such a pair's first and second end at.
const FIRST_ANGLE: f64 = 180.0;
const SECOND_ANGLE: f64 = 90.0;

/// Each end gets a `natural_wormholes` entry holding its point and its bypass, and a `bypasses`
/// entry holding `type="wormhole"`, `active=yes`, the other end's bypass as `linked_to` and its
/// `natural_wormholes` entry as `owner`; each table's new ids follow its highest. Each system lists
/// its end in a `natural_wormholes` list after its `hyperlane` block, or after `star_class` without
/// one. `a`'s end stands at 180° and `b`'s at 90°, just outside each system's `inner_radius`, where
/// the game puts a pair it spawns without a random position.
pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    a: u32,
    b: u32,
    at: Option<PairPoints>,
) -> Result<Message, OpError> {
    if a == b {
        return Err(OpError::WormholeSelf(named(&s.graph, a)));
    }
    for system in [a, b] {
        if !s.graph.systems.contains_key(&system) {
            return Err(OpError::UnknownSystem(system));
        }
    }
    if let Some(PairPoints {
        a: (xa, ya),
        b: (xb, yb),
    }) = at
        && ![xa, ya, xb, yb].iter().all(|v| v.is_finite())
    {
        return Err(OpError::NotFinite);
    }
    let standing = natural_wormholes(&s.doc, &s.graph.systems)?;
    for system in [a, b] {
        if standing.iter().any(|w| w.system == system) {
            return Err(refused_at(
                &s.graph,
                "errors.op.has_natural_wormhole",
                system,
            ));
        }
    }

    let (first, second) = match at {
        Some(points) => (points.a, points.b),
        None => (
            outside(plan, s, a, FIRST_ANGLE)?,
            outside(plan, s, b, SECOND_ANGLE)?,
        ),
    };
    let natural = next_id(&s.doc, Table::Wormhole)?;
    let bypass = next_id(&s.doc, Table::Bypass)?;
    let ends = [
        WormholeEnd {
            id: natural,
            bypass,
            linked_to: bypass + 1,
            system: a,
            at: first,
        },
        WormholeEnd {
            id: natural + 1,
            bypass: bypass + 1,
            linked_to: bypass,
            system: b,
            at: second,
        },
    ];
    let mut naturals = TableEnd::of(&s.doc, Table::Wormhole)?;
    let mut bypasses = TableEnd::of(&s.doc, Table::Bypass)?;
    let owner_type = WORMHOLE_BYPASS.kind_in(&s.doc);
    for end in &ends {
        let text = natural_wormhole_entry(naturals.indent(), end);
        plan.emit(Emitted::Record, naturals.at(), naturals.shape(text));
        let text = wormhole_bypass_entry(bypasses.indent(), end, &owner_type);
        plan.emit(Emitted::Record, bypasses.at(), bypasses.shape(text));
        append(
            plan.edit(&s.doc, end.system)?,
            &lists::system::NATURAL_WORMHOLES,
            &[end.id],
        )?;
    }
    Ok(Message::new("ops.added_wormhole_pair")
        .arg("a", named(&s.graph, a))
        .arg("b", named(&s.graph, b)))
}

/// Both ends' `natural_wormholes` and `bypasses` entries are erased, and their ids leave both
/// systems' `natural_wormholes` and `bypasses` lists, each list going with its last id. Each
/// country's `usable_bypasses` is left for the game to rebuild on load, and a fleet's `bypass_from`
/// and `bypass_to` are left as they are.
pub(crate) fn plan_remove(
    plan: &mut Plan,
    s: &Session,
    a: u32,
    b: u32,
) -> Result<Message, OpError> {
    let standing = natural_wormholes(&s.doc, &s.graph.systems)?;
    let (first, second) = ends(s, &standing, a, b)?;
    let (a, b) = (first.system, second.system);
    for end in [first, second] {
        take_out(plan, s, end)?;
    }
    Ok(Message::new("ops.removed_wormhole_pair")
        .arg("a", named(&s.graph, a))
        .arg("b", named(&s.graph, b)))
}

/// The two ends of the wormhole pair between systems `a` and `b`, the end in `a` first
/// when it names `b`, else the end in `b`.
fn ends<'w>(
    s: &Session,
    standing: &'w [NaturalWormhole],
    a: u32,
    b: u32,
) -> Result<(&'w NaturalWormhole, &'w NaturalWormhole), OpError> {
    for system in [a, b] {
        if !s.graph.systems.contains_key(&system) {
            return Err(OpError::UnknownSystem(system));
        }
    }
    let end_in = |system: u32, partner: u32| {
        standing
            .iter()
            .find(|w| w.system == system && w.kind == WORMHOLE && w.partner == Some(partner))
    };
    let (first, (a, b)) = match (end_in(a, b), end_in(b, a)) {
        (Some(end), _) => (end, (a, b)),
        (None, Some(end)) => (end, (b, a)),
        (None, None) => {
            return Err(refused_between(
                &s.graph,
                "errors.op.not_a_wormhole_pair",
                a,
                b,
            ));
        }
    };
    let second = standing
        .iter()
        .find(|w| w.system == b && Some(w.bypass) == first.linked_to)
        .ok_or_else(|| {
            OpError::refused(
                Message::new("errors.op.wormhole_end_missing")
                    .arg("system", named(&s.graph, a))
                    .arg("partner", named(&s.graph, b)),
            )
        })?;
    Ok((first, second))
}

/// The [`Op::Batch`] that writes the wormhole pair between systems `a` and `b` again at
/// fresh ids: [`Op::RemoveWormholePair`], then [`Op::AddWormholePair`] at the two points
/// it stood at, the end with the lower bypass first. Refused unless one of its bypasses
/// shares a slot with a row the game wrote, which an editor before 0.27.4 numbered so.
pub(crate) fn renumber_op(s: &Session, a: u32, b: u32) -> Result<Op, OpError> {
    let standing = natural_wormholes(&s.doc, &s.graph.systems)?;
    let (mut first, mut second) = ends(s, &standing, a, b)?;
    if second.bypass < first.bypass {
        (first, second) = (second, first);
    }
    let (a, b) = (first.system, second.system);
    let shared = shared_slots(&s.doc, &s.graph.systems)?;
    if !shared
        .iter()
        .any(|row| row.id == first.bypass || row.id == second.bypass)
    {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.wormhole_ids")
                .arg("a", named(&s.graph, a))
                .arg("b", named(&s.graph, b)),
        ));
    }
    Ok(Op::Batch {
        description: Message::new("ops.renumbered_wormhole")
            .arg("a", named(&s.graph, a))
            .arg("b", named(&s.graph, b)),
        ops: vec![
            Op::RemoveWormholePair { a, b },
            Op::AddWormholePair {
                a,
                b,
                at: Some(PairPoints {
                    a: first.at,
                    b: second.at,
                }),
            },
        ],
    })
}

/// The point just outside system `id`'s `inner_radius` at `angle` about its star.
fn outside(plan: &mut Plan, s: &Session, id: u32, angle: f64) -> Result<(f64, f64), OpError> {
    let edit = plan.edit(&s.doc, id)?;
    let span = edit.scalar(&[keys::INNER_RADIUS])?;
    let radius: f64 = edit
        .text(span)
        .parse()
        .map_err(|_| edit.parse_error(span.start, "inner_radius is not a number"))?;
    Ok(point((0.0, 0.0), radius + PAST_INNER_RADIUS, angle))
}

/// Empty one end's `natural_wormholes` and `bypasses` rows, and take their ids out of its
/// system's lists unless `gone` takes the system.
pub(crate) fn empty_end(
    plan: &mut Plan,
    s: &Session,
    end: &NaturalWormhole,
    gone: Gone,
) -> Result<(), OpError> {
    let doc = &s.doc;
    plan.replace(doc, Subject::Record(end.anchor), end.anchor, Vec::new())?;
    if let Some(bypass) = row(doc, Table::Bypass, end.bypass)? {
        plan.replace(
            doc,
            Subject::Record(bypass.anchor),
            bypass.anchor,
            Vec::new(),
        )?;
    }
    if gone.systems.contains(&end.system) {
        return Ok(());
    }
    let edit = plan.edit(doc, end.system)?;
    unlist(edit, &lists::system::NATURAL_WORMHOLES, &[end.id])?;
    unlist(edit, &lists::system::BYPASSES, &[end.bypass])?;
    Ok(())
}

/// Erase one end's `natural_wormholes` and `bypasses` entries, and take their ids out of
/// its system's lists.
fn take_out(plan: &mut Plan, s: &Session, end: &NaturalWormhole) -> Result<(), OpError> {
    plan.erase(&s.doc, Subject::Record(end.anchor), end.anchor)?;
    if let Some(bypass) = row(&s.doc, Table::Bypass, end.bypass)? {
        plan.erase(&s.doc, Subject::Record(bypass.anchor), bypass.anchor)?;
    }
    let edit = plan.edit(&s.doc, end.system)?;
    unlist(edit, &lists::system::NATURAL_WORMHOLES, &[end.id])?;
    // A list that does not name the bypass is left alone: the game writes a bypass into
    // its system's `bypasses` only when it loads the save.
    unlist(edit, &lists::system::BYPASSES, &[end.bypass])?;
    Ok(())
}
