//! What a fleet is doing about a system or a planet that goes.

use crate::cst::Node;
use crate::document::Document;
use crate::format::save::added::rows_where;
use crate::format::save::galaxy::fleets::IDLE;
use crate::format::save::read::table_rows::{IdLines, live};
use crate::format::save::write::fleets::delete_fleet::remove;
use crate::format::save::write::fleets::standing_fleets::present_fleets;
use crate::keys;
use crate::ops::{OpError, Plan};
use crate::projections::read;
use crate::session::Session;
use crate::validate::links::Table;

/// Take out the `current_order` that leads to system `system` of every fleet but `going`. The
/// game drops it itself, and sends the fleet home, but takes out one with no home, and its country
/// with it.
pub(crate) fn turn_back(
    plan: &mut Plan,
    doc: &Document,
    system: u32,
    going: &[u32],
) -> Result<(), OpError> {
    let order = memchr::memmem::Finder::new(keys::CURRENT_ORDER);
    let leads = IdLines::new(keys::ORIGIN, &[system]);
    let fleets = rows_where(doc, Table::Fleet, |bytes| {
        leads.found_in(bytes) && order.find(bytes).is_some()
    })?;
    for fleet in fleets {
        let order = fleet.node.find(keys::CURRENT_ORDER, fleet.src);
        let leads = order.is_some_and(|order| names(order, fleet.src, keys::ORIGIN, &[system]));
        if leads && !going.contains(&fleet.id) {
            remove(plan.edit_record(doc, fleet.anchor)?, keys::CURRENT_ORDER)?;
        }
    }
    Ok(())
}

/// Have each patrol that stands at one of `planets` of system `system`, which go, start its next
/// step: the game takes it on from there, where one left in the step stands still for good. One on
/// its way to a planet goes on by itself.
pub(crate) fn next_step(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    planets: &[u32],
    going: &[u32],
) -> Result<(), OpError> {
    let doc = &s.doc;
    for id in present_fleets(s, system)? {
        let Some(fleet) = live(doc, Table::Fleet, id)? else {
            continue;
        };
        let state = (fleet.node.find(keys::MOVEMENT_MANAGER, fleet.src))
            .and_then(|movement| read::scalar(movement, keys::STATE, fleet.src));
        if state != Some(IDLE) || going.contains(&id) {
            continue;
        }
        let step = (fleet.node.find(keys::ACTIONS, fleet.src))
            .and_then(|actions| actions.find(keys::REPEAT, fleet.src))
            .and_then(|repeat| repeat.find(keys::CURRENT, fleet.src))
            .filter(|step| names(step, fleet.src, keys::PLANET, planets));
        if let Some(step) = step {
            let edit = plan.edit_record(doc, fleet.anchor)?;
            edit.bytes().remove_statement(step.span());
        }
    }
    Ok(())
}

/// Whether `block` has a line `key` naming one of `ids`, at any depth.
fn names(block: &Node, src: &[u8], key: &str, ids: &[u32]) -> bool {
    block.children().iter().any(|child| {
        let id = child.scalar_str(src).and_then(|id| id.parse().ok());
        child.key_str(src) == Some(key) && id.is_some_and(|id| ids.contains(&id))
            || names(child, src, key, ids)
    })
}
