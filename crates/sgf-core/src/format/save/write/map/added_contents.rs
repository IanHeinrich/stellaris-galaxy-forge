//! What stands in a system an op added: its bodies with their deposits, and its megastructures.
//! It goes when the system is removed or rolled again, and follows the system to a lower id.

use std::collections::BTreeSet;

use crate::document::Document;
use crate::entity::views::EntityKind;
use crate::format::save::alloc::SlotTable;
use crate::format::save::read::megastructures::{self, Tied};
use crate::format::save::read_spec::bodies;
use crate::format::save::write::forget;
use crate::format::save::write::map::system_kept::system_rows;
use crate::format::save::write::megastructures::add_habitat::{self, Orbital};
use crate::format::save::write::megastructures::megastructure_links::Takes;
use crate::format::save::write::megastructures::remove_megastructure;
use crate::format::save::write::shared::FreedDeposits;
use crate::format::save::write::table_rows::Gone;
use crate::format::save::{entity, system_statement};
use crate::keys;
use crate::ops::{OpError, Plan, Subject};
use crate::overlay::Anchor;
use crate::projections::read;
use crate::session::Session;

/// How much of a system goes.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Taken {
    /// The system too, whose entry the caller erases.
    Whole,
    /// What stands in it, for others to take its place.
    Contents,
}

/// Take out the bodies and the megastructures an op added in `systems`, what
/// [`remove_megastructure::take_out`] takes with a row included.
pub(crate) fn take_out(
    plan: &mut Plan,
    s: &Session,
    systems: &BTreeSet<u32>,
    taken: Taken,
) -> Result<(), OpError> {
    let doc = &s.doc;
    let mut added = Vec::new();
    let mut rows = Vec::new();
    for &system in systems {
        for planet in bodies(doc, system)? {
            if let Some(slot) = doc.added().get(EntityKind::Planet, planet) {
                added.push((planet, system, slot));
            }
        }
        rows.extend(megastructures(s, system)?);
    }
    let mut deposits = free_added_bodies(plan, doc, &added)?;
    let freed: Vec<u32> = added.iter().map(|&(planet, ..)| planet).collect();
    let going: Vec<u32> = systems.iter().copied().collect();
    let whole = Gone {
        systems: &going,
        planets: &freed,
        bypasses: &[],
    };
    let orbitals = add_habitat::orbitals(s, whole)?;
    let orbital_rows: Vec<Tied> = orbitals.iter().map(Orbital::unhosted).collect();
    rows.retain(|row| orbital_rows.iter().all(|orbital| orbital.id != row.id));
    rows.extend(orbital_rows);
    if !rows.is_empty() {
        let gone = match taken {
            Taken::Whole => whole,
            Taken::Contents => Gone {
                systems: &[],
                ..whole
            },
        };
        let takes = Takes::KNOWN_NONE;
        remove_megastructure::take_out(plan, s, &rows, gone, takes, &mut deposits)?;
    }
    // A reroll writes the system's flags anew, so those go as they do with the system.
    add_habitat::untie(plan, s, whole, &orbitals)?;
    forget::bodies(plan, s, systems, &freed, whole)?;
    deposits.settle(plan, doc)
}

/// Take out the entry of each of `going`, a body an op added with its system and its slot, and
/// those of the deposits an op added on it. The deposits' slots are for the caller to settle, with
/// those of any other it takes out.
pub(crate) fn free_added_bodies(
    plan: &mut Plan,
    doc: &Document,
    going: &[(u32, u32, Anchor)],
) -> Result<FreedDeposits, OpError> {
    let mut planets = SlotTable::planets(doc)?;
    let mut deposits = FreedDeposits::default();
    for &(id, system, slot) in going {
        let subject = Subject::Planet { id, system };
        let (node, src) = entity(doc, subject, slot)?;
        for deposit in read::ids(&node, keys::DEPOSITS, src) {
            if let Some(held) = doc.added().get(EntityKind::Deposit, deposit) {
                deposits.free(plan, doc, deposit, held)?;
            }
        }
        planets.free(plan, doc, subject, id, slot)?;
    }
    planets.settle(plan, doc)?;
    Ok(deposits)
}

/// Have the bodies and the megastructures of system `old`, which takes the id `new`, name it, but
/// for an orbital that goes with its habitat.
pub(crate) fn renumber(plan: &mut Plan, s: &Session, old: u32, new: u32) -> Result<(), OpError> {
    let origin = [keys::COORDINATE, keys::ORIGIN];
    for planet in bodies(&s.doc, old)? {
        plan.edit_planet(&s.doc, planet, new)?
            .set_scalar(&origin, new.to_string())?;
    }
    for tied in megastructures(s, old)? {
        if plan.replaces(Subject::Record(tied.anchor)) {
            continue;
        }
        plan.edit_record(&s.doc, tied.anchor)?
            .set_scalar(&origin, new.to_string())?;
    }
    Ok(())
}

/// The megastructures an op added in `system`. No op moves one the file held into an added
/// system.
fn megastructures(s: &Session, system: u32) -> Result<Vec<Tied>, OpError> {
    let doc = &s.doc;
    let anchor = system_statement(doc, system).ok_or(OpError::UnknownSystem(system))?;
    let (node, src) = entity(doc, Subject::System(system), anchor)?;
    let mut rows = Vec::new();
    for id in system_rows(doc, system, &node, src)? {
        if doc.added().get(EntityKind::Megastructure, id).is_some() {
            rows.extend(megastructures::read(doc, id)?);
        }
    }
    Ok(rows)
}
