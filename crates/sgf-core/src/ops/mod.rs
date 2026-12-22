//! Edit operations: every edit is an [`Op`] with an inverse and a description.
//!
//! One overlay slot per `galactic_object` entity, per `planets.planet` entity and per
//! top-level `nebula` section.
//! The commit is atomic: the document is unchanged on error.
//!
//! `op` holds the vocabulary and its errors, `plan` the planning and the commit; this
//! module applies an op, or a batch of them, and rolls a failed one back.

mod edit;
mod error;
pub(crate) mod history;
mod op;
mod payload;
mod plan;
pub mod rules;
pub mod switches;
mod values;

use crate::document::Document;
use crate::format;
use crate::message::Message;
use crate::overlay::Anchor;
use crate::projections::galaxy::{GalaxyGraph, Lane};
use crate::session::Session;

pub use crate::format::save::system_spec::{
    BeltSpec, BodyKind, BodySpec, PrimaryName, SpecAnomaly, SpecBody, SpecDigSite, SpecEventTarget,
    SpecMegastructure, SpecMegastructurePlace, SpecStar, SpecTarget, SystemAdd, SystemExtras,
    SystemSpec,
};
pub use crate::format::save::write::add_systems::BULK_ADD_CAP;
pub use crate::format::save::write::game_tables::SPAWN_BUFFER;
pub use crate::format::save::write::initializer_counter::initializer_counts;
pub use crate::format::save::write::name_pool::{free_nebula_names, free_star_names};
pub use crate::format::save::write::precursor::{holds_precursor, precursor_taken};
pub use crate::format::save::write::precursor_planet::{
    PrecursorPlanetRefusal, RegionPlanet, region_planets,
};
pub use crate::projections::geometry::{
    BELT_SCATTER, MOON_RING_FIRST, MOON_RING_STEP, OVERLAP_TOLERANCE, STORED_ORBIT_SLACK,
    SystemRadii,
};
pub use edit::Subject;
#[cfg(test)]
pub(crate) use edit::spliced;
pub(crate) use edit::{BufEdit, Edit, blank_slot, replace_lengths};
pub use error::{
    AddedKind, MegastructureEdit, MegastructureRefusal, OpError, ParseAt, PrecursorTaker,
    RefusedStructure, RingPart, StarEdit,
};
pub use op::{DetailsReach, Kinds, Op, OpReach};
pub use payload::*;
pub(crate) use plan::{Emitted, Plan, Planned, slots};
pub(crate) use values::{Recorded, Values};

/// The systems, planets, megastructure rows and ambient objects an op added, in the order it
/// wrote them. A writer that adds more than its inverse names lists them through
/// [`Plan::created`]; for any other op they are read from the inverse that takes them out
/// again. A planet comes before its moons.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Created {
    pub systems: Vec<u32>,
    pub planets: Vec<u32>,
    pub megastructures: Vec<u32>,
    pub ambient_objects: Vec<u32>,
}

impl Created {
    pub fn is_empty(&self) -> bool {
        self.systems.is_empty()
            && self.planets.is_empty()
            && self.megastructures.is_empty()
            && self.ambient_objects.is_empty()
    }

    /// What the op whose inverse is `inverse` added, as that inverse names it.
    fn of_inverse(inverse: &Op) -> Self {
        let mut created = Self::default();
        created.read(inverse);
        created
    }

    fn read(&mut self, inverse: &Op) {
        match inverse {
            Op::Batch { ops, .. } => ops.iter().rev().for_each(|op| self.read(op)),
            Op::RemoveSystem { system } => self.systems.push(*system),
            Op::RemoveSystems { systems } => self.systems.extend(systems),
            Op::RemoveBody { body } => self.planets.push(*body),
            Op::RemoveMegastructure { megastructure, .. } => {
                self.megastructures.push(*megastructure);
            }
            Op::RemoveAmbientObject { ambient_object } => {
                self.ambient_objects.push(*ambient_object);
            }
            Op::RemoveRingWorld { written, .. } => {
                self.planets.extend(&written.planets);
                self.megastructures.extend(&written.rows);
            }
            _ => {}
        }
    }

    /// `self` followed by `next`.
    fn then(mut self, next: Self) -> Self {
        self.systems.extend(next.systems);
        self.planets.extend(next.planets);
        self.megastructures.extend(next.megastructures);
        self.ambient_objects.extend(next.ambient_objects);
        self
    }
}

/// The record of one committed op: what changed, how to describe it, and the bytes
/// needed to undo and redo it without re-running the op.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Applied {
    pub op: Op,
    pub description: Message,
    pub inverse: Op,
    /// Per replaced statement: the slot content it displaced (no slot = the original).
    pub before: Vec<(Anchor, Recorded)>,
    /// Per replaced statement, in the order of `before`: the bytes now standing for it (no
    /// slot = the line an erasure took having swallowed it).
    pub after: Vec<(Anchor, Recorded)>,
    /// The entities the op rewrote and the systems its nebula edits reassigned, sorted
    /// and deduplicated.
    pub touched: Vec<Subject>,
    /// The systems whose id the op changed, each as its id before and after, `None` after
    /// for one it removed; read together, not in turn. A save's removal of a system added
    /// in the session renumbers the systems added after it, so that ids stay dense, and its
    /// deletion of one the file held takes out that id alone.
    pub renumbered: Vec<(u32, Option<u32>)>,
    /// The save's `meta` before and after, when the op rewrote it.
    pub meta: Option<MetaEdit>,
    /// What the op added.
    pub created: Created,
    /// The ops it was applied as, where it or a member of it is made of others.
    pub parts: Vec<Op>,
}

impl Applied {
    /// The op, the members of a batch and the ops any of them was made of.
    pub(crate) fn every_op(&self) -> impl Iterator<Item = &Op> {
        let members: &[Op] = match &self.op {
            Op::Batch { ops, .. } => ops,
            _ => &[],
        };
        std::iter::once(&self.op).chain(members).chain(&self.parts)
    }
}

/// The `meta` bytes an op displaced and wrote, each `None` for the bytes as loaded.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MetaEdit {
    pub before: Option<Vec<u8>>,
    pub after: Option<Vec<u8>>,
}

impl MetaEdit {
    /// `first`'s edit followed by `second`'s, as one.
    fn then(first: Option<Self>, second: Option<Self>) -> Option<Self> {
        match (first, second) {
            (Some(first), Some(second)) => Some(Self {
                before: first.before,
                after: second.after,
            }),
            (first, second) => first.or(second),
        }
    }
}

/// The [`Op::RestoreEntities`] that undoes the edit described as `description` by writing
/// `entities` back as they stood.
pub(crate) fn restored_inverse(description: &Message, entities: Vec<SavedEntity>) -> Op {
    Op::RestoreEntities {
        description: Message::new("ops.undid").arg("edit", description.clone()),
        entities,
    }
}

/// Apply `op` to the session's document and projection.
pub(crate) fn apply(session: &mut Session, op: Op) -> Result<Applied, OpError> {
    match op {
        Op::Batch { description, ops } => apply_batch(session, description, ops),
        op => apply_member(session, op),
    }
}

/// The description and the ops of the batch that `op`, an op made of others, writes, as
/// planned against `graph`; `None` for an op its format writes itself.
pub(crate) fn composed(
    graph: &GalaxyGraph,
    op: &Op,
) -> Option<Result<(Message, Vec<Op>), OpError>> {
    match op {
        Op::RotateSystems {
            systems,
            pivot,
            degrees,
            nebulae,
        } => Some(
            rules::rotation::decide(graph, systems, *pivot, *degrees, *nebulae)
                .map(|rotation| (rotation.describe(), rotation.ops())),
        ),
        _ => None,
    }
}

/// Apply one op that is not a batch: one made of others as the batch of them, recorded as
/// itself.
fn apply_member(session: &mut Session, op: Op) -> Result<Applied, OpError> {
    let Some(batch) = composed(&session.graph, &op) else {
        return apply_one(session, op);
    };
    op.check_kind(session.kind())?;
    let (description, ops) = batch?;
    let applied = apply_batch(session, description, ops.clone())?;
    Ok(Applied {
        op,
        parts: ops,
        ..applied
    })
}

/// Apply one op that is not a batch, and keep beside each row it added what the bytes
/// cannot say, so a later op, in the same batch or not, finds it there.
fn apply_one(session: &mut Session, op: Op) -> Result<Applied, OpError> {
    let applied = commit_one(session, op)?;
    Ok(kept(session, applied))
}

/// `applied`, with what it added noted in it and in the document.
fn kept(session: &mut Session, mut applied: Applied) -> Applied {
    if applied.created.is_empty() {
        applied.created = Created::of_inverse(&applied.inverse);
    }
    if let Some(added) = session.doc.added_mut() {
        added.keep_written(&applied.inverse);
    }
    applied
}

/// Apply together the members `ops`, what is left of a batch, goes on with that the format
/// plans in one; returns how many that was. The document is unchanged on an error.
fn apply_run(session: &mut Session, ops: &[Op]) -> Result<Option<(usize, Applied)>, OpError> {
    let mut plan = Plan::new();
    let Some((count, planned)) = session.format().write_run(&mut plan, session, ops)? else {
        return Ok(None);
    };
    let applied = plan.commit(session, ops[0].clone(), planned)?;
    Ok(Some((count, kept(session, applied))))
}

fn commit_one(session: &mut Session, op: Op) -> Result<Applied, OpError> {
    op.check_kind(session.kind())?;
    let mut plan = Plan::new();
    let planned = session.format().write(&mut plan, session, &op)?;
    let first = plan.commit(session, op, planned)?;
    let mut plan = Plan::new();
    let second = match session.format().follow_up(&mut plan, session, &first.op) {
        Ok(None) => return Ok(first),
        Ok(Some(planned)) => {
            debug_assert!(first.op.reach().follow_up, "{}", first.op.name());
            plan.commit(session, first.op.clone(), planned)
        }
        Err(e) => Err(e),
    };
    match second {
        Ok(second) => Ok(joined(first, second)),
        Err(e) => {
            rollback(session, &first.before, &first.touched, first.meta.as_ref());
            Err(e)
        }
    }
}

/// The two committed steps of one op as the one edit history records, described and
/// inverted by the first.
fn joined(first: Applied, second: Applied) -> Applied {
    let mut touched = first.touched;
    touched.extend(second.touched);
    touched.sort_unstable();
    touched.dedup();
    Applied {
        renumbered: then(&first.renumbered, &second.renumbered),
        meta: MetaEdit::then(first.meta, second.meta),
        created: first.created.then(second.created),
        before: [first.before, second.before].concat(),
        after: [first.after, second.after].concat(),
        touched,
        ..first
    }
}

fn apply_batch(
    session: &mut Session,
    description: Message,
    ops: Vec<Op>,
) -> Result<Applied, OpError> {
    if ops.is_empty() {
        return Err(OpError::EmptyBatch);
    }
    if ops.iter().any(|op| matches!(op, Op::Batch { .. })) {
        return Err(OpError::NestedBatch);
    }
    let op = Op::Batch {
        description: description.clone(),
        ops: ops.clone(),
    };
    let mut members: Vec<Applied> = Vec::with_capacity(ops.len());
    let mut left = ops.as_slice();
    let mut runs = true;
    while let Some(member) = left.first() {
        if runs {
            match apply_run(session, left) {
                Ok(Some((count, applied))) => {
                    members.push(applied);
                    left = &left[count..];
                    continue;
                }
                Ok(None) => {}
                // One at a time, the member at fault gives its own refusal.
                Err(_) => runs = false,
            }
        }
        match apply_member(session, member.clone()) {
            Ok(applied) => {
                members.push(applied);
                left = &left[1..];
            }
            Err(e) => {
                let before: Vec<_> = members.iter().flat_map(|m| m.before.clone()).collect();
                let touched: Vec<_> = members.iter().flat_map(|m| m.touched.clone()).collect();
                let meta = members.iter().fold(None, |meta, member| {
                    MetaEdit::then(meta, member.meta.clone())
                });
                rollback(session, &before, &touched, meta.as_ref());
                return Err(e);
            }
        }
    }
    let mut inverses = Vec::with_capacity(members.len());
    let mut before = Vec::new();
    let mut after = Vec::new();
    let mut touched = Vec::new();
    let mut renumbered = Vec::new();
    let mut meta = None;
    let mut created = Created::default();
    let mut parts = Vec::new();
    for member in members {
        match member.inverse {
            Op::Batch { ops, .. } => inverses.extend(ops.into_iter().rev()),
            inverse => inverses.push(inverse),
        }
        before.extend(member.before);
        after.extend(member.after);
        touched.extend(member.touched);
        renumbered = then(&renumbered, &member.renumbered);
        meta = MetaEdit::then(meta, member.meta);
        created = created.then(member.created);
        parts.extend(member.parts);
    }
    inverses.reverse();
    touched.sort_unstable();
    touched.dedup();
    Ok(Applied {
        op,
        description: description.clone(),
        inverse: Op::Batch {
            description,
            ops: inverses,
        },
        before,
        after,
        touched,
        renumbered,
        meta,
        created,
        parts,
    })
}

/// `first`'s renumbering followed by `second`'s, as one: an id `second` names is the id
/// `first` left, so it is traced back to the id it had before `first`.
fn then(first: &[(u32, Option<u32>)], second: &[(u32, Option<u32>)]) -> Vec<(u32, Option<u32>)> {
    let lookup = |id: u32| {
        second
            .iter()
            .find(|&&(old, _)| old == id)
            .map(|&(_, new)| new)
    };
    let mut out: Vec<(u32, Option<u32>)> = first
        .iter()
        .map(|&(old, mid)| (old, mid.and_then(|mid| lookup(mid).unwrap_or(Some(mid)))))
        .collect();
    for &(mid, new) in second {
        let traced = first
            .iter()
            .any(|&(old, left)| old == mid || left == Some(mid));
        if !traced {
            out.push((mid, new));
        }
    }
    out.retain(|&(old, new)| new != Some(old));
    out
}

/// The lane `a`-`b` as the projection lists it on either end.
pub(crate) fn projected_lane(graph: &GalaxyGraph, a: u32, b: u32) -> Option<&Lane> {
    graph.lane(a, b).or_else(|| graph.lane(b, a))
}

/// Put back `before` (in reverse) and the `meta` the op rewrote, if any, and re-project what
/// they cover.
fn rollback(
    session: &mut Session,
    before: &[(Anchor, Recorded)],
    touched: &[Subject],
    meta: Option<&MetaEdit>,
) {
    history::restore_before(&mut session.doc, before, meta);
    // The bytes being restored were projected successfully before the op began.
    let _ = refresh(
        &mut session.doc,
        &mut session.graph,
        touched,
        &slots(before),
    );
}

/// Re-extract each touched entity from its current bytes, as the document's format
/// reads them; `slots` are the overlay slots the edit wrote. Returns the systems a
/// nebula edit reassigned.
pub(crate) fn refresh(
    doc: &mut Document,
    graph: &mut GalaxyGraph,
    touched: &[Subject],
    slots: &[Anchor],
) -> Result<Vec<Subject>, OpError> {
    format::of(doc.kind()).refresh(doc, graph, touched, slots)
}
