//! `RemoveMegastructure`: a `megastructures` row an op added taken out again, on its own or with
//! the added system it stands in.

use std::collections::BTreeSet;

use crate::document::Document;
use crate::entity::views::EntityKind;
use crate::format::save::added::row;
use crate::format::save::alloc::SlotTable;
use crate::format::save::read::megastructures::{self, Tied, system_flag};
use crate::format::save::write::flags::drop_flags;
use crate::format::save::write::megastructures::add_megastructure::counts;
use crate::format::save::write::megastructures::construction;
use crate::format::save::write::megastructures::megastructure_links::{
    Takes, drop_bypasses, unlink_beside,
};
use crate::format::save::write::shared::FreedDeposits;
use crate::format::save::write::table_rows::Gone;
use crate::format::save::{entity_in, system_statement};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{listed, named, type_name, with_parts};
use crate::ops::{
    AddedKind, BodyMarks, MegastructureConstruction, OpError, ParseAt, Plan, Subject,
};
use crate::overlay::Anchor;
use crate::projections::read;
use crate::session::Session;
use crate::validate::links::Table;

/// A `megastructures` row `AddMegastructure` or `AddHabitat` added since the file was opened, taken
/// out again: it gives its slot back as an added body does, and it is unlinked as
/// `DeleteMegastructure` unlinks a row: its id leaves the system's `megastructures`, the owner's
/// `owned_megastructures` and the body's `megastructure` or `megastructures`, and the body loses
/// the planet flags its add wrote, or without a record of them, those `DeleteMegastructure` takes
/// without marks. The row's bypass is erased, and its id leaves the system's `bypasses` and every
/// other bypass's lists; an L-Gate's system loses the flag `lgate` unless it had the flag when the
/// file was opened. What the add's construction wrote goes too, as much of it as is still there:
/// each modifier item, each deposit, a body's deleted since included, which gives its slot back as
/// `RemoveDeposit` gives back an added one, and each variable lowered, its line going at 0 and the
/// owner's `variables` with its last line when the file held neither.
pub(crate) fn plan_remove(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    marks: &BodyMarks,
) -> Result<Message, OpError> {
    let tied = megastructures::read(&s.doc, id)?.ok_or(OpError::UnknownEntity {
        table: Table::Megastructure,
        id,
    })?;
    if s.doc.added().get(EntityKind::Megastructure, id).is_none() {
        return Err(OpError::NotAdded {
            kind: AddedKind::Megastructure,
            id,
            name: Message::new("core.entity_hash.megastructure").arg("id", id.to_string()),
        });
    }
    let system = origin(&tied)?;
    let written = s.doc.added().written(id);
    let takes = match written.and_then(|written| written.body_flags.as_ref()) {
        Some(flags) => Takes::Written { flags, marks },
        None => Takes::Marks(marks),
    };
    let mut deposits = FreedDeposits::default();
    let rows = std::slice::from_ref(&tied);
    let taken = take_out(plan, s, rows, Gone::default(), takes, &mut deposits)?;
    deposits.settle(plan, &s.doc)?;
    let removed = Message::new("ops.removed_megastructure")
        .arg("id", id.to_string())
        .arg("kind", type_name(&s.graph.names, &tied.kind))
        .arg("system", named(&s.graph, system));
    Ok(with_parts(
        removed,
        listed(counts(&taken)).into_iter().collect(),
    ))
}

/// Take out `rows`, each added since the file was opened, as [`plan_remove`] takes one, leaving
/// alone what `gone` takes whole. Their constructions' deposits go through `deposits`, which the
/// caller settles. Returns what of their constructions was still there.
pub(crate) fn take_out(
    plan: &mut Plan,
    s: &Session,
    rows: &[Tied],
    gone: Gone,
    takes: Takes,
    deposits: &mut FreedDeposits,
) -> Result<MegastructureConstruction, OpError> {
    let doc = &s.doc;
    let mut table = SlotTable::megastructures(doc)?;
    let marks = doc.added().marks();
    let mut built = Vec::new();
    let mut bypasses = Vec::new();
    let mut flags = BTreeSet::new();
    for tied in rows {
        let system = origin(tied)?;
        let written = doc.added().written(tied.id);
        if let Some(construction) = written.and_then(|written| written.construction.as_ref()) {
            let mut left = construction.clone();
            for &(_, body) in marks.lost.iter().filter(|(row, _)| *row == tied.anchor) {
                left.leave_body(body);
            }
            built.push((system, tied.owner, left));
        }
        if let Some(bypass) = tied.bypass {
            bypasses.push((system, bypass));
            let flag = row(doc, Table::Bypass, bypass)?
                .and_then(|row| system_flag(&read::text(&row.node, keys::TYPE, row.src)));
            flags.extend(flag.map(|flag| (system, flag)));
        }
        let subject = Subject::Record(tied.anchor);
        table.free(plan, doc, subject, tied.id, tied.anchor)?;
    }
    table.settle(plan, doc)?;
    let taken = construction::take_back(plan, s, &built, gone, deposits)?;
    unlink_beside(plan, s, rows, gone, takes)?;
    drop_bypasses(plan, s, &bypasses, gone)?;
    for (system, flag) in flags {
        if !gone.systems.contains(&system) && !held_when_opened(doc, system, flag)? {
            drop_flags(plan.edit(doc, system)?, |f| f == flag)?;
        }
    }
    Ok(taken)
}

fn origin(tied: &Tied) -> Result<u32, OpError> {
    (tied.system).ok_or_else(|| OpError::parse(ParseAt::Record, 0, "missing coordinate.origin"))
}

/// Whether system `system` had the flag `flag` when the file was opened. A system an op
/// added had none.
fn held_when_opened(doc: &Document, system: u32, flag: &str) -> Result<bool, OpError> {
    let Some(Anchor::Original(span)) = system_statement(doc, system) else {
        return Ok(false);
    };
    let src = span.slice(doc.original());
    let entity =
        entity_in(src).map_err(|e| OpError::parse(ParseAt::System(system), e.offset, e.reason))?;
    Ok(entity.is_some_and(|node| read::has_flag(&node, src, flag)))
}
