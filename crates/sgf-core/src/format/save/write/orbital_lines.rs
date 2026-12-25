//! `AddOrbitalLine` and `RemoveOrbitalLine`: one entry of the top-level `orbital_line` table
//! and its id in the system's `orbital_line` list. The table keeps no counter: a new line
//! takes the id past the highest the table has held, and the system lists it after its
//! `planet` lines, where the game writes the list, in ascending order. A removal leaves the
//! entry's tombstone, `<id>=none`, and drops the list with its last id: the game writes no
//! empty one. A line added since the file was opened gives its slot back instead.

use crate::cst::Node;
use crate::document::Document;
use crate::emit::coord;
use crate::emit::system::{OrbitalLineEntry, orbital_line_entry};
use crate::format::save::added::{Table, rows};
use crate::format::save::alloc::{self, Slot, SlotTable};
use crate::format::save::orbital_lines::{self, Stood, listed};
use crate::format::save::read_spec::bodies;
use crate::format::save::write::id_list::{Emptied, items, statement, unlist_in};
use crate::format::save::write::move_system::splice_coordinate;
use crate::format::save::write::place::{self, insert_key};
use crate::format::save::write::planet_entry::named_planet;
use crate::format::save::write::shared::write_slot;
use crate::format::save::{
    entity, planet_entity, planet_system, system_statement, writes_randomized,
};
use crate::keys;
use crate::message::Message;
use crate::number;
use crate::ops::rules::bodies::check_radius;
use crate::ops::rules::named;
use crate::ops::{Edit, Emitted, LineCoordinate, Op, OpError, Plan, Planned, Subject};
use crate::overlay::Anchor;
use crate::projections::geometry::{Body, STORED_ORBIT_SLACK};
use crate::projections::read;
use crate::session::Session;

/// A line about the centre names the null id as its `moon_of` and stands at 0, 0; one about a body
/// names the body, its point and the system. The coordinate ends `randomized=no` as the table's
/// other entries do, or in a table with none as 3.x and 4.6 saves write it.
pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    orbit: f64,
    around: Option<u32>,
    line: Option<u32>,
    coordinate: Option<LineCoordinate>,
) -> Result<Planned, OpError> {
    check_radius(orbit, "errors.what.orbit_line_orbit")?;
    let mut table = SlotTable::orbital_lines(&s.doc)?;
    let held = system_lines(&s.doc, system)?;
    let centre = centre_name(s, system, around)?;
    if held.iter().any(|stood| stood.line.at(orbit, around)) {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.orbit_line_at")
                .arg("centre", centre)
                .arg("orbit", number(orbit)),
        ));
    }
    let coordinate = match (coordinate, around) {
        (Some(coordinate), _) => coordinate,
        (None, None) => LineCoordinate {
            at: (0.0, 0.0),
            origin: None,
        },
        (None, Some(body)) => LineCoordinate {
            at: planet_point(s, system, body, line.is_none())?,
            origin: Some(system),
        },
    };
    let slot = match line {
        Some(id) => slot_back(&s.doc, &mut table, id)?,
        None => table.append(),
    };
    let id = slot.id();
    let entry = OrbitalLineEntry {
        id,
        orbit,
        moon_of: around,
        at: coordinate.at,
        origin: coordinate.origin,
        randomized: row_randomized(&s.doc)?,
    };
    let text = |indent: &[u8]| orbital_line_entry(indent, &entry);
    write_slot(plan, &s.doc, slot, &mut table, Emitted::Record, text)?;
    list(plan.edit(&s.doc, system)?, id)?;
    Ok(Planned {
        description: match around {
            Some(body) => {
                Message::new("ops.added_orbit_line_around").arg("body", body_name(s, body)?)
            }
            None => Message::new("ops.added_orbit_line").arg("system", named(&s.graph, system)),
        }
        .arg("orbit", number(orbit)),
        inverse: Op::RemoveOrbitalLine { system, line: id },
    })
}

pub(crate) fn plan_remove(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    line: u32,
) -> Result<Planned, OpError> {
    SlotTable::orbital_lines(&s.doc)?;
    let (node, src) = system_entity(&s.doc, system)?;
    if !listed(&node, src).contains(&line) {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.no_orbit_line")
                .arg("system", named(&s.graph, system))
                .arg("line", line.to_string()),
        ));
    }
    let stood = orbital_lines::entry(&s.doc, line)?.ok_or_else(|| {
        Subject::System(system).parse_error(0, format!("orbit line {line} has no entry"))
    })?;
    free_entries(plan, &s.doc, &[(line, stood.anchor)])?;
    unlist(plan.edit(&s.doc, system)?, line)?;
    let around = stood.line.around;
    Ok(Planned {
        description: match around {
            Some(body) => {
                Message::new("ops.removed_orbit_line_around").arg("body", body_name(s, body)?)
            }
            None => Message::new("ops.removed_orbit_line").arg("system", named(&s.graph, system)),
        }
        .arg("orbit", number(stood.line.orbit)),
        inverse: Op::AddOrbitalLine {
            system,
            orbit: stood.line.orbit,
            around,
            line: Some(line),
            coordinate: Some(stood.coordinate()),
        },
    })
}

/// The orbit lines system `id` lists that the table holds.
pub(crate) fn system_lines(doc: &Document, id: u32) -> Result<Vec<Stood>, OpError> {
    let (node, src) = system_entity(doc, id)?;
    Ok(orbital_lines::of_system(doc, &node, src)?)
}

fn system_entity(doc: &Document, id: u32) -> Result<(Node, &[u8]), OpError> {
    let anchor = system_statement(doc, id).ok_or(OpError::UnknownSystem(id))?;
    entity(doc, Subject::System(id), anchor)
}

/// What a line about `around` is drawn about, as a refusal names it: the body, or the system.
fn centre_name(s: &Session, system: u32, around: Option<u32>) -> Result<Message, OpError> {
    match around {
        Some(body) => body_name(s, body),
        None => Ok(named(&s.graph, system)),
    }
}

/// "to Sol #12", or "around Earth #3" for a line about a body.
/// A body as a description names it, by its id alone once the save no longer holds it: a
/// line outlives its planet.
fn body_name(s: &Session, body: u32) -> Result<Message, OpError> {
    match named_planet(s, body) {
        Err(OpError::UnknownPlanet(_)) => {
            Ok(Message::new("core.entity_hash.planet").arg("id", body.to_string()))
        }
        named => named,
    }
}

/// Body `body`'s point, as a line about it names it, refused when `listed` and system `system`
/// does not list it.
fn planet_point(s: &Session, system: u32, body: u32, listed: bool) -> Result<(f64, f64), OpError> {
    let not_a_body = OpError::NotABody { body, system };
    if listed && !bodies(&s.doc, system)?.contains(&body) {
        return Err(not_a_body);
    }
    let (node, src) = match planet_entity(&s.doc, body) {
        Err(OpError::UnknownPlanet(_)) => return Err(not_a_body),
        found => found?,
    };
    if listed && planet_system(&node, src, body)? != system {
        return Err(not_a_body);
    }
    let at = read::coordinate(&node, src).map_err(|reason| {
        OpError::parse(crate::ops::ParseAt::Body(body), node.span().start, reason)
    })?;
    Ok(at)
}

/// The slot line `id` is written back in: the one its tombstone stands in, or the one past
/// the end when the table's end has given its slot back.
fn slot_back(doc: &Document, table: &mut SlotTable, id: u32) -> Result<Slot, OpError> {
    if orbital_lines::entry(doc, id)?.is_some() {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.orbit_line_in_table").arg("id", id.to_string()),
        ));
    }
    if let Some(tombstone) = table.dead_slot(id) {
        return Ok(table.reuse(id, tombstone));
    }
    if table.next_appended() == id {
        return Ok(table.append());
    }
    Err(OpError::unchanged(
        Message::new("errors.unchanged.orbit_line_no_slot").arg("id", id.to_string()),
    ))
}

/// Whether a new entry ends its coordinate with `randomized=no`: as the table's first live
/// entry does, or as the save's version writes it when the table holds none.
fn row_randomized(doc: &Document) -> Result<bool, OpError> {
    let first = rows(doc, Table::OrbitalLine)?.into_iter().next();
    Ok(match first {
        Some(row) => row
            .node
            .find(keys::COORDINATE, row.src)
            .is_some_and(|c| c.find(keys::RANDOMIZED, row.src).is_some()),
        None => writes_randomized(doc),
    })
}

/// Leave each line's slot as a tombstone, or give back the slot an add took.
fn free_entries(plan: &mut Plan, doc: &Document, lines: &[(u32, Anchor)]) -> Result<(), OpError> {
    let mut table: Option<SlotTable> = None;
    for &(id, anchor) in lines {
        let subject = Subject::Record(anchor);
        if doc.added().get(Table::OrbitalLine, id).is_none() {
            plan.replace(doc, subject, anchor, alloc::tombstone(id).into_bytes())?;
            continue;
        }
        let table = match &mut table {
            Some(table) => table,
            None => table.insert(SlotTable::orbital_lines(doc)?),
        };
        table.free(plan, doc, subject, id, anchor)?;
    }
    if let Some(table) = table {
        table.settle(plan, doc)?;
    }
    Ok(())
}

/// Take out the lines system `system` lists about a body of `bodies`, or every line it lists
/// when `bodies` is `None`, as [`plan_remove`] takes one out, its list left as it stands when
/// the system itself goes.
pub(crate) fn remove_lines(
    plan: &mut Plan,
    doc: &Document,
    system: u32,
    bodies: Option<&[u32]>,
) -> Result<(), OpError> {
    let about = |stood: &Stood| {
        bodies.is_none_or(|ids| stood.line.around.is_some_and(|body| ids.contains(&body)))
    };
    let gone: Vec<(u32, Anchor)> = system_lines(doc, system)?
        .iter()
        .filter(|stood| about(stood))
        .map(|stood| (stood.line.id, stood.anchor))
        .collect();
    if gone.is_empty() {
        return Ok(());
    }
    free_entries(plan, doc, &gone)?;
    if bodies.is_some() {
        let edit = plan.edit(doc, system)?;
        for &(id, _) in &gone {
            unlist(edit, id)?;
        }
    }
    Ok(())
}

/// Carry to `orbit` the lines system `from` lists at `old`'s orbit about what it orbits, unless
/// another body of `bodies`, `from`'s, shares that orbit or system `to` already lists a line at
/// `orbit` about the same centre, and return the lines carried as they stood. A line moving to
/// another system leaves `from`'s list for `to`'s. A player keeps a line for the body it was
/// added for.
pub(crate) fn carry_lines(
    plan: &mut Plan,
    doc: &Document,
    [from, to]: [u32; 2],
    bodies: &[Body],
    old: &Body,
    orbit: f64,
) -> Result<Vec<Stood>, OpError> {
    let shared = bodies.iter().any(|b| {
        b.id != old.id
            && b.parent == old.parent
            && (b.orbit - old.orbit).abs() <= STORED_ORBIT_SLACK
    });
    let taken = system_lines(doc, to)?
        .iter()
        .any(|stood| stood.line.at(orbit, old.parent));
    if shared || taken || (from == to && coord(orbit) == coord(old.orbit)) {
        return Ok(Vec::new());
    }
    let carried: Vec<Stood> = system_lines(doc, from)?
        .into_iter()
        .filter(|stood| stood.line.at(old.orbit, old.parent))
        .collect();
    for stood in &carried {
        plan.edit_record(doc, stood.anchor)?
            .set_scalar(&[keys::ORBIT], coord(orbit))?;
        if from != to {
            unlist(plan.edit(doc, from)?, stood.line.id)?;
            list(plan.edit(doc, to)?, stood.line.id)?;
        }
    }
    if !carried.is_empty() {
        plan.stale(Subject::System(from));
        plan.stale(Subject::System(to));
    }
    Ok(carried)
}

/// Point the lines system `old` lists about its bodies at its new id, `new`.
pub(crate) fn renumber_lines(
    plan: &mut Plan,
    doc: &Document,
    old: u32,
    new: u32,
) -> Result<(), OpError> {
    for stood in system_lines(doc, old)? {
        if stood.origin == Some(old) {
            plan.edit_record(doc, stood.anchor)?
                .set_scalar(&[keys::COORDINATE, keys::ORIGIN], new.to_string())?;
        }
    }
    Ok(())
}

/// Move the lines system `from` lists about a body of `bodies` to system `to`, as the bodies
/// move there: off `from`'s list and onto `to`'s, their origin `to` and their point moved by
/// `step`.
pub(crate) fn move_lines(
    plan: &mut Plan,
    doc: &Document,
    [from, to]: [u32; 2],
    bodies: &[u32],
    step: (f64, f64),
) -> Result<(), OpError> {
    let moving: Vec<Stood> = system_lines(doc, from)?
        .into_iter()
        .filter(|stood| stood.line.around.is_some_and(|body| bodies.contains(&body)))
        .collect();
    for stood in &moving {
        let edit = plan.edit_record(doc, stood.anchor)?;
        let (x, y) = stood.line.at;
        splice_coordinate(edit, x + step.0, y + step.1)?;
        edit.set_scalar(&[keys::COORDINATE, keys::ORIGIN], to.to_string())?;
        unlist(plan.edit(doc, from)?, stood.line.id)?;
        list(plan.edit(doc, to)?, stood.line.id)?;
    }
    Ok(())
}

/// Put `id` in the system's `orbital_line` in ascending order, writing the list after its
/// last `planet` line when it has none.
fn list(edit: &mut Edit, id: u32) -> Result<(), OpError> {
    let entity = edit.entity()?;
    let block = entity.find(keys::ORBITAL_LINE, &edit.buf).cloned();
    let last_planet = entity
        .find_all(keys::PLANET, &edit.buf)
        .last()
        .map(Node::span);
    let text = |indent: &[u8]| statement(indent, keys::ORBITAL_LINE, &[id]);
    let Some(block) = block else {
        return match last_planet {
            Some(planet) => {
                let line = text(&edit.indent(planet.start));
                edit.bytes().insert_after(planet.end, &line);
                Ok(())
            }
            None => insert_key(edit, &[], &place::system::ORBITAL_LINE, text),
        };
    };
    let later = items(edit, &block).into_iter().find(|&(item, _)| item > id);
    match later {
        Some((_, span)) => {
            edit.insert(span.start, format!("{id} ").into_bytes());
            Ok(())
        }
        None => {
            crate::format::save::write::id_list::append_in(edit, &block, keys::ORBITAL_LINE, &[id])
        }
    }
}

/// Take `id` out of the system's `orbital_line`, and the list with it when nothing else is
/// left in it.
fn unlist(edit: &mut Edit, id: u32) -> Result<(), OpError> {
    let block = edit.entity()?.find(keys::ORBITAL_LINE, &edit.buf).cloned();
    match block.map(|block| unlist_in(edit, &block, &[id], Emptied::Drop)) {
        Some(1..) => Ok(()),
        _ => Err(edit.parse_error(0, format!("the system lists no orbit line {id}"))),
    }
}
