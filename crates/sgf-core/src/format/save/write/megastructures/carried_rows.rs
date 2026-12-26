//! The `megastructures` rows tied to a planet that goes to another system. The game never moves a
//! row with its planet, so the move takes each along.

use crate::cst::Node;
use crate::format::save::read::megastructures::{self, Tied, rows_on};
use crate::format::save::read::planet_entry::label_planet;
use crate::format::save::write::id_list::{Emptied, append, unlist};
use crate::format::save::write::map::move_system::splice_coordinate;
use crate::format::save::write::megastructures::delete_megastructure::live_bypass;
use crate::format::save::write::place;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{FURNACE_FLAG, named_megastructure};
use crate::ops::{OpError, Plan};
use crate::projections::read;
use crate::session::Session;

/// The rows tied to planet `planet`, whose entry is `node`, for a move to another system. Refused
/// for a row that belongs to its system rather than the planet: a ring world's, one whose build
/// leaves something on its whole system, and one that stands for a bypass.
pub(crate) fn going_with(
    s: &Session,
    planet: u32,
    node: &Node,
    src: &[u8],
) -> Result<Vec<Tied>, OpError> {
    let types = s.ring_world_types();
    let mut going = Vec::new();
    for id in rows_on(&s.doc, planet)? {
        let Some(tied) = megastructures::read(&s.doc, id)? else {
            continue;
        };
        // A type no install defines is told by the flag an Arc Furnace leaves on its planet.
        let system_wide = types
            .is_system_wide(&tied.kind)
            .unwrap_or_else(|| read::has_flag(node, src, FURNACE_FLAG));
        let kept = if types.is_ring_row(&tied.kind) {
            Some("errors.op.planet_kept_by_ring_world")
        } else if system_wide {
            Some("errors.op.planet_kept_by_system_megastructure")
        } else if live_bypass(&s.doc, &tied)?.is_some() {
            Some("errors.op.planet_kept_by_bypass")
        } else {
            None
        };
        if let Some(kept) = kept {
            return Err(OpError::refused(
                Message::new(kept).arg("body", label_planet(s, planet)).arg(
                    "megastructure",
                    named_megastructure(&s.graph.names, &tied.kind, id),
                ),
            ));
        }
        going.push(tied);
    }
    Ok(going)
}

/// Take `rows` to system `to` with their planets, which move by `step` out of system `from`: each
/// row's point shifts with its planet and takes the new `origin`, and its id goes from the
/// `megastructures` of the system it stood in to `to`'s. A row an earlier move left in a system
/// other than `from` goes to its planet's own new point, which `at` gives.
pub(crate) fn carry_rows(
    plan: &mut Plan,
    s: &Session,
    rows: &[Tied],
    [from, to]: [u32; 2],
    step: (f64, f64),
    at: impl Fn(u32) -> Option<(f64, f64)>,
) -> Result<(), OpError> {
    for tied in rows {
        let edit = plan.edit_record(&s.doc, tied.anchor)?;
        let stood = match tied.system {
            Some(system) if system == from => read::coordinate(edit.entity()?, &edit.buf).ok(),
            _ => None,
        };
        let point = match stood {
            Some((x, y)) => Some((x + step.0, y + step.1)),
            None => tied.planet.and_then(&at),
        };
        if let Some((x, y)) = point {
            splice_coordinate(edit, x, y)?;
        }
        edit.set_scalar(&[keys::COORDINATE, keys::ORIGIN], to.to_string())?;
        if let Some(system) = tied
            .system
            .filter(|&system| system != to && s.graph.systems.contains_key(&system))
        {
            let edit = plan.edit(&s.doc, system)?;
            unlist(edit, keys::MEGASTRUCTURES, &[tied.id], Emptied::Drop)?;
        }
    }
    let ids: Vec<u32> = rows
        .iter()
        .filter(|tied| tied.system != Some(to))
        .map(|tied| tied.id)
        .collect();
    append(plan.edit(&s.doc, to)?, &place::system::MEGASTRUCTURES, &ids)
}
