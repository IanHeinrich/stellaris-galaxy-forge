//! Edit operations: every edit is an [`Op`] with a description, which undo takes back
//! by the bytes it recorded.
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
mod names;
mod op;
mod payload;
mod plan;
mod planet_class;
mod reach;
pub(crate) mod relies;
pub mod rules;
pub mod switches;
mod values;

use std::slice;

use crate::document::Document;
use crate::format;
use crate::format::save::marks::Marks;
use crate::format::save::searched;
use crate::message::Message;
use crate::overlay::Anchor;
use crate::projections::galaxy::{GalaxyGraph, Lane};
use crate::session::Session;

pub use crate::format::save::read::colony_loss::colony_loss;
pub use crate::format::save::read::initializer_counter::initializer_counts;
pub use crate::format::save::read::name_pool::{free_nebula_names, free_star_names};
pub use crate::format::save::read::precursors::{
    PrecursorPlanetRefusal, PrecursorTaker, RegionPlanet, holds_precursor, precursor_taken,
    region_planets,
};
pub use crate::format::save::system_spec::{
    BeltSpec, BodyKind, BodySpec, PrimaryName, SpecAnomaly, SpecBody, SpecDigSite, SpecEventTarget,
    SpecHabitat, SpecMegastructure, SpecMegastructurePlace, SpecOrbitLine, SpecStar, SpecTarget,
    StarLetter, SystemAdd, SystemExtras, SystemSpec,
};
pub use crate::format::save::write::game_tables::SPAWN_BUFFER;
pub use crate::projections::geometry::{
    BELT_SCATTER, MOON_RING_FIRST, MOON_RING_STEP, OVERLAP_TOLERANCE, STORED_ORBIT_SLACK,
    SystemRadii,
};
pub use edit::Subject;
pub(crate) use edit::{BufEdit, Edit, ListBegun, blank_slot, replace_lengths};
pub(crate) use error::MegastructureEdit;
pub use error::{
    AddedKind, MegastructureRefusal, OpError, ParseAt, RefusedStructure, RingPart, StarEdit,
    TextFault,
};
pub use op::Op;
pub use payload::*;
pub(crate) use plan::{Emitted, Plan, anchors};
pub use planet_class::*;
pub use reach::{DetailsReach, Kinds, OpReach};
pub use relies::Relies;
pub(crate) use relies::check_read;
pub use rules::systems::BULK_ADD_CAP;
use values::Slots;
pub(crate) use values::{Recorded, Replaced, Values};

/// The systems, planets, megastructure rows and ambient objects an op added, in the order it
/// wrote them, as its writer lists them through [`Plan::created`]. A planet comes before its
/// moons.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Created {
    pub systems: Vec<u32>,
    pub planets: Vec<u32>,
    pub megastructures: Vec<u32>,
    pub ambient_objects: Vec<u32>,
}

impl Created {
    /// Add what the next edit added.
    fn extend(&mut self, next: Self) {
        self.systems.extend(next.systems);
        self.planets.extend(next.planets);
        self.megastructures.extend(next.megastructures);
        self.ambient_objects.extend(next.ambient_objects);
    }
}

/// The record of one committed op: what changed, how to describe it, and the bytes
/// needed to undo and redo it without re-running the op.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Applied {
    pub op: Op,
    pub description: Message,
    /// The slots it wrote, each once, in the order they were first written.
    pub slots: Vec<Replaced>,
    /// The entities the op rewrote and the systems its nebula edits reassigned, sorted
    /// and deduplicated.
    pub touched: Vec<Subject>,
    /// The systems whose id the op changed, each as its id before and after, `None` after
    /// for one it removed; read together, not in turn. A save's removal of a system added
    /// in the session renumbers the systems added after it, so that ids stay dense, and its
    /// deletion of one the file held takes out that id alone.
    pub renumbered: Vec<(u32, Option<u32>)>,
    pub beside: Beside,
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

/// What an op changed beside its slots, each before and after, `None` where it changed nothing.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Beside {
    /// The save's `meta` bytes, themselves `None` for the bytes as loaded.
    pub meta: Option<Change<Option<Vec<u8>>>>,
    /// What the session's adds left on other things.
    pub marks: Option<Change<Marks>>,
}

impl Beside {
    /// Add what the next edit changed.
    fn extend(&mut self, next: Self) {
        self.meta = Change::then(self.meta.take(), next.meta);
        self.marks = Change::then(self.marks.take(), next.marks);
    }
}

/// A value an op replaced, and the one it wrote.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Change<T> {
    pub before: T,
    pub after: T,
}

impl<T> Change<T> {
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

/// Apply `op` to the session's document and projection; returns its record.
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
        return commit_one(session, op);
    };
    op.check_kind(session.kind())?;
    check_read(session, &op)?;
    let (description, ops) = batch?;
    let mut plan = Plan::new();
    let applied = match plan_whole(&mut plan, session, &ops)? {
        true => plan.commit(session, op.clone(), description)?,
        false => apply_batch(session, description, ops.clone())?,
    };
    Ok(Applied {
        op,
        parts: ops,
        ..applied
    })
}

/// Plan `op` against the session, refused first while an entry it relies on can't be read.
pub(crate) fn plan_one(plan: &mut Plan, session: &Session, op: &Op) -> Result<Message, OpError> {
    check_read(session, op)?;
    let (description, searched) = searched::during(|| session.format().write(plan, session, op));
    let description = description.map_err(|e| relies::by_name(session, e))?;
    relies::check_planned(session, slice::from_ref(op), searched)?;
    Ok(description)
}

/// Plan in one all of `ops`, which one op is made of; `false`, with nothing planned, where the
/// format doesn't write them so.
pub(crate) fn plan_whole(plan: &mut Plan, session: &Session, ops: &[Op]) -> Result<bool, OpError> {
    for op in ops {
        check_read(session, op)?;
    }
    let (run, searched) = searched::during(|| session.format().write_run(plan, session, ops));
    let Some((count, _)) = run.map_err(|e| relies::by_name(session, e))? else {
        return Ok(false);
    };
    debug_assert_eq!(count, ops.len(), "all of them or none");
    relies::check_planned(session, ops, searched)?;
    Ok(true)
}

/// Apply together the members `ops`, what is left of a batch, goes on with that the format
/// plans in one; returns how many that was. The document is unchanged on an error.
fn apply_run(session: &mut Session, ops: &[Op]) -> Result<Option<(usize, Applied)>, OpError> {
    let mut plan = Plan::new();
    let (run, searched) = searched::during(|| session.format().write_run(&mut plan, session, ops));
    let Some((count, description)) = run? else {
        return Ok(None);
    };
    for op in &ops[..count] {
        check_read(session, op)?;
    }
    relies::check_planned(session, &ops[..count], searched)?;
    let applied = plan.commit(session, ops[0].clone(), description)?;
    Ok(Some((count, applied)))
}

fn commit_one(session: &mut Session, op: Op) -> Result<Applied, OpError> {
    op.check_kind(session.kind())?;
    let mut plan = Plan::new();
    let description = plan_one(&mut plan, session, &op)?;
    let first = plan.commit(session, op, description)?;
    let mut plan = Plan::new();
    let second = match session.format().follow_up(&mut plan, session, &first.op) {
        Ok(None) => return Ok(first),
        Ok(Some(description)) => {
            debug_assert!(first.op.reach().follow_up, "{}", first.op.name());
            plan.commit(session, first.op.clone(), description)
        }
        Err(e) => Err(e),
    };
    let (op, description) = (first.op.clone(), first.description.clone());
    let mut steps = Steps::default();
    steps.add(&session.doc, first);
    match second {
        Ok(second) => {
            steps.add(&session.doc, second);
            Ok(steps.finish(op, description))
        }
        Err(e) => {
            steps.roll_back(session);
            Err(e)
        }
    }
}

/// The records of the edits made so far for one op, as the one record history keeps.
#[derive(Default)]
struct Steps {
    slots: Slots,
    touched: Vec<Subject>,
    renumbered: Vec<(u32, Option<u32>)>,
    beside: Beside,
    created: Created,
    parts: Vec<Op>,
}

impl Steps {
    /// Add the edit just made to `doc`.
    fn add(&mut self, doc: &Document, edit: Applied) {
        self.slots.add(doc, edit.slots);
        self.touched.extend(edit.touched);
        self.renumbered = then(&self.renumbered, &edit.renumbered);
        self.beside.extend(edit.beside);
        self.created.extend(edit.created);
        self.parts.extend(edit.parts);
    }

    /// Put back all of them.
    fn roll_back(self, session: &mut Session) {
        let written = self.slots.written();
        rollback(session, written, &self.touched, &self.beside);
    }

    /// The record of `op`, which made them.
    fn finish(self, op: Op, description: Message) -> Applied {
        let mut touched = self.touched;
        touched.sort_unstable();
        touched.dedup();
        Applied {
            op,
            description,
            slots: self.slots.into_written(),
            touched,
            renumbered: self.renumbered,
            beside: self.beside,
            created: self.created,
            parts: self.parts,
        }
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
    let mut steps = Steps::default();
    let mut left = ops.as_slice();
    let mut runs = true;
    while let Some(member) = left.first() {
        if runs {
            match apply_run(session, left) {
                Ok(Some((count, applied))) => {
                    steps.add(&session.doc, applied);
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
                steps.add(&session.doc, applied);
                left = &left[1..];
            }
            Err(e) => {
                steps.roll_back(session);
                return Err(e);
            }
        }
    }
    let op = Op::Batch {
        description: description.clone(),
        ops,
    };
    Ok(steps.finish(op, description))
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

/// Put back what stood in `slots` (in reverse) and what the op changed `beside` them, and
/// re-project what they cover.
fn rollback(session: &mut Session, slots: &[Replaced], touched: &[Subject], beside: &Beside) {
    history::restore_before(&mut session.doc, slots, beside);
    // The bytes being restored were projected successfully before the op began.
    let _ = refresh(
        &mut session.doc,
        &mut session.graph,
        touched,
        &anchors(slots),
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

#[cfg(test)]
mod tests {
    use super::{Op, Recorded, apply, apply_run};
    use crate::document::Document;
    use crate::message::Message;
    use crate::session::Session;

    #[test]
    fn a_batch_keeps_one_before_and_one_after_for_each_entry_it_writes() {
        let text = "static_galaxy_scenario = {\n\tsystem = { id = \"0\" position = { x = 0 y = 0 } }\n\tsystem = { id = \"1\" position = { x = 5 y = 0 } }\n}\n";
        let doc = Document::from_scenario_bytes(text.as_bytes().to_vec()).unwrap();
        let mut session = Session::from_document(None, doc).unwrap();
        let rename = |system, name: &str| Op::RenameSystem {
            system,
            name: name.to_owned(),
        };
        let ops = vec![rename(0, "One"), rename(1, "Two"), rename(0, "Three")];
        let description = Message::text("Three names");
        let applied = apply(&mut session, Op::Batch { description, ops }).unwrap();
        let after: Vec<_> = applied
            .slots
            .iter()
            .map(|replaced| {
                assert_eq!(replaced.before, Recorded::Slot(None));
                match &replaced.after {
                    Recorded::Slot(Some(after)) => String::from_utf8_lossy(after).into_owned(),
                    other => panic!("not a whole statement: {other:?}"),
                }
            })
            .collect();
        assert_eq!(
            after,
            [
                "system = { id = \"0\" name = \"Three\" position = { x = 0 y = 0 } }",
                "system = { id = \"1\" name = \"Two\" position = { x = 5 y = 0 } }",
            ]
        );
    }

    /// The slots are in the order they were first written, which is another when the systems
    /// change hands one after another, each reading and writing its empires again.
    #[test]
    fn a_batch_gives_systems_to_an_empire_in_one_plan() {
        let sample = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/4.4-early.sav");
        let mut session = Session::open(sample).expect("the sample");
        let ops: Vec<Op> = [137, 3]
            .map(|system| Op::SetSystemOwner {
                system,
                country: Some(0),
            })
            .into();
        let run = apply_run(&mut session.clone(), &ops).expect("a plan");
        let (count, together) = run.expect("a run");
        assert_eq!(count, ops.len());

        let mut each = session.clone();
        let singly = ops.iter().map(|op| apply(&mut each, op.clone()));
        let singly: Vec<_> = singly
            .flat_map(|one| one.expect("it is taken").slots)
            .collect();
        assert!(
            singly.len() > together.slots.len(),
            "an empire is written twice"
        );

        let description = Message::text("Two systems");
        let batch = apply(&mut session, Op::Batch { description, ops }).expect("a batch");
        assert!(batch.slots == together.slots, "one after another");
    }
}
