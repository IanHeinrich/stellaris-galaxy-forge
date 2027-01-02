//! The refusal of an op while an entry of the save it relies on can't be read.

use std::collections::BTreeSet;

use super::Relies;
use crate::document::Document;
use crate::entity::views::EntityKind;
use crate::format::save::loaded;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::systems;
use crate::ops::{Op, OpError, ParseAt};
use crate::projections::galaxy::{GalaxyGraph, Nebula, ProjectionError, Skip, SystemNode};
use crate::session::Session;
use crate::validate::links::{Table, Tables};
use crate::validate::unread;

/// Refuse `op` while an entry it relies on, and doesn't name, can't be read.
pub(crate) fn check_read(s: &Session, op: &Op) -> Result<(), OpError> {
    if let Some(index) = op.named_nebula()
        && let Some(skip) = s.graph.skipped().entry(keys::NEBULA, index as u64)
        && matches!(skip.error, ProjectionError::Entity { .. })
    {
        return Err(unread_nebula(&s.doc, &s.graph, index));
    }
    let relies = op.relies();
    let repair = repairs(s, op);
    for skip in s.graph.skipped().all() {
        if relies_on_part(s, relies, op, skip) {
            return Err(match unplaced(s, skip) {
                Some(system) => systems::unplaced(&s.graph, system),
                None => refused(unread::entry(&s.doc, &s.graph, skip)),
            });
        }
    }
    if relies.neighbours
        && let Some(system) = unread_neighbour(s, op)
    {
        return Err(unread_row(&s.doc, &s.graph, Table::System, system));
    }
    if relies.distances
        && !repair
        && let Some(system) = unplaced_neighbour(s, op)
    {
        return Err(systems::unplaced(&s.graph, system));
    }
    if relies.lanes
        && !repair
        && let Some(system) = unread_lanes(s, op)
    {
        return Err(unread_row(&s.doc, &s.graph, Table::System, system));
    }
    if let Some(section) = s.doc.loaded().unread_section(&s.doc, relies.takes) {
        return Err(refused(unread::section(section)));
    }
    check_tables(s, op, relies.tables())
}

/// Refuse `op` while a row of `tables` it doesn't name can't be read.
fn check_tables(s: &Session, op: &Op, tables: Tables) -> Result<(), OpError> {
    for table in tables.iter() {
        let Ok(rows) = s.doc.loaded().unread_in(&s.doc, table) else {
            return Err(refused(unread::section(table.section())));
        };
        let named = op.names(table);
        if let Some(&id) = rows.iter().find(|id| !named.contains(id)) {
            return Err(unread_row(&s.doc, &s.graph, table, id));
        }
    }
    Ok(())
}

/// Refuse `ops`, which their writer has planned in one, when a row they name can't be read, or one
/// of a table in `searched` that none of them relies on. The writer went past it, as the removal
/// of a lane goes past an end the save doesn't hold.
pub(in crate::ops) fn check_planned(
    s: &Session,
    ops: &[Op],
    searched: Tables,
) -> Result<(), OpError> {
    let relied = (ops.iter()).fold(Tables::default(), |all, op| all.and(op.relies().tables()));
    let beyond = searched.without(relied);
    for op in ops {
        debug_assert_eq!(beyond.iter().next(), None, "{} looks through it", op.name());
        check_tables(s, op, beyond)?;
        let mut unread = None;
        op.each_named(&mut |table, id| {
            if unread.is_none() && !loaded::reads_row(&s.doc, table, id) {
                unread = Some(unread_row(&s.doc, &s.graph, table, id));
            }
        });
        if let Some(refused) = unread {
            return Err(refused);
        }
    }
    Ok(())
}

/// The refusal of an edit that needs row `id` of `table`, which can't be read. The table is looked
/// through for it, so that the issues list what the refusal names.
pub(crate) fn unread_row(doc: &Document, g: &GalaxyGraph, table: Table, id: u32) -> OpError {
    doc.loaded().unread_rows(doc, table);
    refused(unread::row(doc, g, table, id))
}

/// The refusal of an edit that needs nebula `index`, of which something can't be read.
pub(crate) fn unread_nebula(doc: &Document, g: &GalaxyGraph, index: usize) -> OpError {
    refused(unread::nebula(doc, g, index))
}

/// `error` of an edit's writer, or the refusal by its name where it stands in an entry the issues
/// list. A part of one that is there and holds no number is written over; one that is gone isn't.
pub(in crate::ops) fn by_name(s: &Session, error: OpError) -> OpError {
    let OpError::Parse { at, .. } = &error else {
        return error;
    };
    let (section, id) = match *at {
        ParseAt::System(id) => (keys::GALACTIC_OBJECT, u64::from(id)),
        ParseAt::Country(id) => (keys::COUNTRY, u64::from(id)),
        ParseAt::Nebula(index) => (keys::NEBULA, index as u64),
        _ => return error,
    };
    match s.graph.skipped().entry(section, id) {
        Some(skip) => refused(unread::entry(&s.doc, &s.graph, skip)),
        None => error,
    }
}

fn refused(entry: Message) -> OpError {
    OpError::refused(Message::new("errors.op.relies_on_unread").arg("entry", entry))
}

/// The first system that can't be read, doesn't stand among those `op` names and has a lane with
/// one of them, by what either says.
fn unread_neighbour(s: &Session, op: &Op) -> Option<u32> {
    let named = op.names(Table::System);
    let theirs = named.iter().filter_map(|id| s.graph.systems.get(id));
    let led_to: BTreeSet<u32> = (theirs.flat_map(|system| &system.lanes))
        .map(|lane| lane.to)
        .collect();
    let unread = s.doc.loaded().unread_rows(&s.doc, Table::System);
    let mut unread = unread.into_iter().filter(|id| !named.contains(id));
    unread.find(|&id| {
        led_to.contains(&id) || {
            let ends = unread::lane_ends(&s.doc, id);
            named.iter().any(|named| ends.contains(named))
        }
    })
}

/// The first system with a lane to one `op` names, and not one of them, whose position can't be
/// read.
fn unplaced_neighbour(s: &Session, op: &Op) -> Option<u32> {
    let named = op.names(Table::System);
    let leads = |from: &SystemNode| from.lanes.iter().any(|lane| named.contains(&lane.to));
    let led_to = |id: u32| {
        let theirs = named.iter().filter_map(|id| s.graph.systems.get(id));
        theirs
            .flat_map(|system| &system.lanes)
            .any(|lane| lane.to == id)
    };
    let unplaced = (s.graph.systems.values()).filter(|system| !system.knows_place());
    unplaced
        .filter(|system| !named.contains(&system.id))
        .filter(|system| leads(system) || led_to(system.id))
        .map(|system| system.id)
        .min()
}

/// The system `skip` is about, when it is its position that can't be read.
fn unplaced(s: &Session, skip: &Skip) -> Option<u32> {
    let (section, id) = skip.error.place();
    let id = u32::try_from(id.filter(|_| section == keys::GALACTIC_OBJECT)?).ok()?;
    let system = s.graph.systems.get(&id)?;
    (!system.knows_place()).then_some(id)
}

/// The first system `op` names, or one on a lane with it, with a lane that doesn't say where it
/// goes: it may be the other end of one the op changes.
fn unread_lanes(s: &Session, op: &Op) -> Option<u32> {
    let named = op.names(Table::System);
    let systems = &s.graph.systems;
    let unread = |system: &&SystemNode| system.unread.lanes > 0;
    let leads = |from: &SystemNode| from.lanes.iter().any(|lane| named.contains(&lane.to));
    let theirs = named.iter().filter_map(|id| systems.get(id));
    let led_to = theirs.clone().flat_map(|system| &system.lanes);
    let neighbours = led_to.filter_map(|lane| systems.get(&lane.to));
    let leading = systems.values().filter(unread).filter(|from| leads(from));
    (theirs.chain(neighbours).filter(unread).chain(leading))
        .map(|system| system.id)
        .min()
}

/// Whether a line of `nebula` that names a system `op` takes away, or may, can't be read: a member
/// line without an id or a key, or any when the nebula can't be read as a `whole`. The deletion of a
/// system the save was opened with leaves its member lines to the game. Every other removal gives the
/// systems after the first that goes new ids.
fn names_one_that_goes(s: &Session, nebula: &Nebula, whole: bool, op: &Op) -> bool {
    if let Op::DeleteSystem { system } = op
        && s.doc.added().get(EntityKind::System, *system).is_none()
    {
        return false;
    }
    let first = op.names(Table::System).into_iter().min();
    let goes = |&id: &u32| first.is_none_or(|first| id >= first);
    let unread = &nebula.unread_members;
    unread.any || unread.these.iter().any(goes) || (!whole && nebula.systems.iter().any(goes))
}

/// Whether `op`, which relies on `relies`, is held back by `skip`: a part of an entry, a section or
/// a nebula. The rows of the tables have [`loaded::Loaded::unread_in`].
fn relies_on_part(s: &Session, relies: Relies, op: &Op, skip: &Skip) -> bool {
    let part = matches!(skip.error, ProjectionError::EntityField { .. });
    match skip.error.place() {
        (keys::PLAYER, _) => relies.player,
        (keys::NEBULA, id) => {
            let nebula = id.and_then(|at| s.graph.nebulae.get(usize::try_from(at).ok()?));
            let whole = !matches!(skip.error, ProjectionError::Entity { .. });
            relies.nebulae && nebula.is_none_or(|nebula| names_one_that_goes(s, nebula, whole, op))
        }
        (keys::GALACTIC_OBJECT, Some(id)) if part => {
            let named = op.names(Table::System);
            relies.places && !named.iter().any(|&named| u64::from(named) == id)
        }
        _ => false,
    }
}

/// Whether `op` gives a place to a system whose own can't be read. What can't be read beside it
/// doesn't hold it back, or two such systems would hold each other.
fn repairs(s: &Session, op: &Op) -> bool {
    let system = match op {
        Op::MoveSystem { system, .. } => *system,
        Op::MoveSystems { moves } => match &moves[..] {
            [only] => only.system,
            _ => return false,
        },
        _ => return false,
    };
    let system = s.graph.systems.get(&system);
    system.is_some_and(|system| !system.knows_place())
}
