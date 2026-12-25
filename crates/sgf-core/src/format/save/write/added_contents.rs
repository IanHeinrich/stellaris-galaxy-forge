//! What stands in a system an op added: its bodies with their deposits, and its megastructures.
//! It goes when the system is removed or rolled again, and follows the system to a lower id.

use std::collections::BTreeSet;

use crate::entity::views::EntityKind;
use crate::format::save::alloc::SlotTable;
use crate::format::save::read_spec::bodies;
use crate::format::save::write::forget;
use crate::format::save::write::megastructure_links::{self, Takes, Tied};
use crate::format::save::write::remove_megastructure;
use crate::format::save::write::shared::FreedDeposits;
use crate::format::save::write::system_kept::system_rows;
use crate::format::save::write::table_rows::Gone;
use crate::format::save::{entity, system_statement};
use crate::keys;
use crate::ops::{OpError, Plan, Subject};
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
    let mut planets = SlotTable::planets(doc)?;
    let mut deposits = FreedDeposits::default();
    let mut freed = Vec::new();
    let mut rows = Vec::new();
    for &system in systems {
        for planet in bodies(doc, system)? {
            let Some(slot) = doc.added().get(EntityKind::Planet, planet) else {
                continue;
            };
            let subject = Subject::Planet { id: planet, system };
            let (node, src) = entity(doc, subject, slot)?;
            for deposit in read::ids(&node, keys::DEPOSITS, src) {
                if let Some(held) = doc.added().get(EntityKind::Deposit, deposit) {
                    deposits.free(plan, doc, deposit, held)?;
                }
            }
            planets.free(plan, doc, subject, planet, slot)?;
            freed.push(planet);
        }
        rows.extend(megastructures(s, system)?);
    }
    if !rows.is_empty() {
        let going: Vec<u32> = systems.iter().copied().collect();
        let gone = Gone {
            systems: match taken {
                Taken::Whole => &going,
                Taken::Contents => &[],
            },
            planets: &freed,
            bypasses: &[],
        };
        let takes = Takes::KNOWN_NONE;
        remove_megastructure::take_out(plan, s, &rows, gone, takes, &mut deposits)?;
    }
    forget::bodies(plan, s, systems, &freed)?;
    planets.settle(plan, doc)?;
    deposits.settle(plan, doc)
}

/// Have the bodies and the megastructures of system `old`, which takes the id `new`, name it.
pub(crate) fn renumber(plan: &mut Plan, s: &Session, old: u32, new: u32) -> Result<(), OpError> {
    let origin = [keys::COORDINATE, keys::ORIGIN];
    for planet in bodies(&s.doc, old)? {
        plan.edit_planet(&s.doc, planet, new)?
            .set_scalar(&origin, new.to_string())?;
    }
    for tied in megastructures(s, old)? {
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
            rows.extend(megastructure_links::read(doc, id)?);
        }
    }
    Ok(rows)
}
