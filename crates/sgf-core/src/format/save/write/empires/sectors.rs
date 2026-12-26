//! A sector that loses colonies or a system. The game keeps one whose `local_capital` goes only when
//! the empire's new capital is in it. Any other it drops within a day, whatever colonies are left
//! there, and makes a new one of the systems within the month. Keeping a normal sector is the editor's
//! choice, because its name and settings are the player's.

use crate::NULL_ID;
use crate::document::Document;
use crate::format::save::added::{Row, rows};
use crate::format::save::read::table_rows::{is_live, some_id};
use crate::format::save::write::empires::holdings::{capital_without, most_pops};
use crate::format::save::write::id_list::{held, unlist};
use crate::format::save::write::lists;
use crate::format::save::write::table_rows::{country_edit, tombstone_all};
use crate::format::save::{entity, system_statement};
use crate::keys;
use crate::ops::{OpError, Plan, Subject};
use crate::projections::read;
use crate::session::Session;
use crate::validate::links::Table;

/// The `type` of the sector an empire has around its capital.
const CORE: &str = "core_sector";

/// Take system `system`, which goes, out of its sector, and give each sector whose
/// `local_capital` is one of the colonies `going` its [`next_capital`]. One that gets none or has no
/// system left goes, as the game takes it: its systems are in no sector.
pub(crate) fn lose(
    plan: &mut Plan,
    s: &Session,
    going: &[u32],
    system: Option<u32>,
) -> Result<(), OpError> {
    if going.is_empty() && system.is_none() {
        return Ok(());
    }
    let doc = &s.doc;
    for sector in rows(doc, Table::Sector)? {
        let listed = read::ids(&sector.node, keys::SYSTEMS, sector.src);
        let left: Vec<u32> = (listed.iter().copied())
            .filter(|&id| Some(id) != system)
            .collect();
        let capital = some_id(&sector.node, keys::LOCAL_CAPITAL, sector.src);
        let headless = capital.is_some_and(|capital| going.contains(&capital));
        if !headless && left.len() == listed.len() {
            continue;
        }
        let capital = match headless {
            true => next_capital(plan, doc, &sector, &left, going)?,
            false => capital,
        };
        if left.is_empty() || (headless && capital.is_none()) {
            drop_sector(plan, doc, &sector, &left)?;
            continue;
        }
        let edit = plan.edit_record(doc, sector.anchor)?;
        if let Some(system) = system {
            unlist(edit, &lists::other::SECTOR_SYSTEMS, &[system])?;
        }
        if let Some(capital) = capital.filter(|_| headless) {
            edit.set_scalar(&[keys::LOCAL_CAPITAL], capital.to_string())?;
        }
    }
    Ok(())
}

/// The empire's capital when it is in `systems`, or else the colony with the most pops of those the
/// sector's owner has there, but for `going`. A core sector gets the empire's capital or none.
fn next_capital(
    plan: &mut Plan,
    doc: &Document,
    sector: &Row,
    systems: &[u32],
    going: &[u32],
) -> Result<Option<u32>, OpError> {
    let owner = some_id(&sector.node, keys::OWNER, sector.src);
    let (owned, empires) = match owner {
        Some(owner) if is_live(doc, Table::Country, owner)? => {
            let edit = country_edit(plan, doc, owner)?;
            let empires = capital_without(doc, edit.entity()?, &edit.buf, going)?;
            (held(edit, &lists::country::OWNED_PLANETS)?, empires)
        }
        _ => return Ok(None),
    };
    let mut colonies = Vec::new();
    for &system in systems {
        let Some(anchor) = system_statement(doc, system) else {
            continue;
        };
        let (node, src) = entity(doc, Subject::System(system), anchor)?;
        colonies.extend(read::ids(&node, keys::COLONIES, src));
    }
    colonies.retain(|colony| owned.contains(colony));
    if let Some(capital) = empires.filter(|capital| colonies.contains(capital)) {
        return Ok(Some(capital));
    }
    match read::scalar(&sector.node, keys::TYPE, sector.src) {
        Some(CORE) => Ok(None),
        _ => most_pops(doc, &colonies, going),
    }
}

/// Leave the sector's tombstone, its owner without it and `systems` in no sector.
fn drop_sector(
    plan: &mut Plan,
    doc: &Document,
    sector: &Row,
    systems: &[u32],
) -> Result<(), OpError> {
    tombstone_all(plan, doc, &[(Table::Sector, sector.id, sector.anchor)])?;
    if let Some(owner) = some_id(&sector.node, keys::OWNER, sector.src)
        && is_live(doc, Table::Country, owner)?
    {
        let edit = country_edit(plan, doc, owner)?;
        unlist(edit, &lists::country::SECTORS, &[sector.id])?;
    }
    for &system in systems {
        let edit = plan.edit(doc, system)?;
        if some_id(edit.entity()?, keys::SECTOR, &edit.buf) == Some(sector.id) {
            edit.set_scalar(&[keys::SECTOR], NULL_ID.to_string())?;
        }
    }
    Ok(())
}
