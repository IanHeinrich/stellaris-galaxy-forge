//! Astral rifts, and the dig sites fleets work as they explore a rift: a fleet or a leader leaving
//! one halfway, a rift losing its station, and the rifts of a system that goes.

use crate::NULL_ID;
use crate::cst::Node;
use crate::document::Document;
use crate::format::save::read::table_rows::{Found, IdLines, live, live_where, some_id, some_ids};
use crate::format::save::write::fleets::fleet_teardown::Dead;
use crate::format::save::write::fleets::move_fleet::bring_back;
use crate::keys;
use crate::ops::{Edit, OpError, Plan};
use crate::projections::read;
use crate::session::Session;
use crate::validate::links::Table;

/// The `status` of an astral rift no fleet explores, whatever chapters are behind it.
const WAITING: &str = "waiting_for_explorer";
/// The statuses of an astral rift a fleet is exploring.
const EXPLORING: [&str; 2] = ["in_progress", "event_choice"];

/// Write the null id over fleet `fleet` in the dig site it excavates and the astral rift it
/// explores. A rift it was still exploring keeps its progress and waits for another explorer.
pub(crate) fn leave_sites(plan: &mut Plan, s: &Session, fleet: u32) -> Result<bool, OpError> {
    let doc = &s.doc;
    let mut left = false;
    for (table, key) in [
        (Table::Site, keys::EXCAVATOR_FLEET),
        (Table::Rift, keys::EXPLORER_FLEET),
    ] {
        let lines = IdLines::new(key, &[fleet]);
        let named: Vec<(u32, Found<'_>)> = live_where(
            doc,
            table,
            |bytes| lines.found_in(bytes),
            |row, src| read::scalar_u32(row, key, src) == Some(fleet),
        )?;
        for (_, found) in named {
            let edit = plan.edit_record(doc, found.anchor)?;
            edit.set_scalar(&[key], NULL_ID.to_string())?;
            if table == Table::Rift && explored(&found.node, found.src) {
                stop_exploring(edit)?;
            }
            left = true;
        }
    }
    Ok(left)
}

/// Whether a fleet is exploring astral rift `rift`.
fn explored(rift: &Node, src: &[u8]) -> bool {
    read::scalar(rift, keys::STATUS, src).is_some_and(|status| EXPLORING.contains(&status))
}

/// Take the leader and the country off an astral rift, which waits for another explorer. Its
/// `explorer_fleet` is the caller's.
fn stop_exploring(edit: &mut Edit) -> Result<(), OpError> {
    edit.set_scalar(&[keys::LEADER], NULL_ID.to_string())?;
    edit.set_scalar(&[keys::EXPLORER], NULL_ID.to_string())?;
    edit.set_scalar(&[keys::STATUS], WAITING.to_owned())
}

/// Leave each astral rift one of `leaders` is exploring as one whose explorer left it halfway: it
/// keeps its progress and waits for another, and the fleet comes back.
pub(crate) fn lose_leaders(plan: &mut Plan, s: &Session, leaders: &[u32]) -> Result<(), OpError> {
    let doc = &s.doc;
    let lines = IdLines::new(keys::LEADER, leaders);
    let led = live_where(
        doc,
        Table::Rift,
        |bytes| lines.found_in(bytes),
        |rift, src| some_id(rift, keys::LEADER, src).is_some_and(|id| leaders.contains(&id)),
    )?;
    let mut back = Vec::new();
    for (_, rift) in led {
        if !explored(&rift.node, rift.src) {
            continue;
        }
        let edit = plan.edit_record(doc, rift.anchor)?;
        edit.set_scalar(&[keys::EXPLORER_FLEET], NULL_ID.to_string())?;
        stop_exploring(edit)?;
        back.extend(some_id(&rift.node, keys::EXPLORER_FLEET, rift.src));
    }
    bring_back(plan, s, &back, None)
}

/// Leave each astral rift one of `fleets` is the station of with no station and no owner, who
/// holds a rift only through its station.
pub(crate) fn lose_stations(
    plan: &mut Plan,
    doc: &Document,
    fleets: &[u32],
) -> Result<(), OpError> {
    const STATION: &str = keys::SHIPCLASS_ORBITAL_STATION;
    let lines = IdLines::new(STATION, fleets);
    let rifts = live_where(
        doc,
        Table::Rift,
        |bytes| lines.found_in(bytes),
        |rift, src| some_id(rift, STATION, src).is_some_and(|id| fleets.contains(&id)),
    )?;
    for (_, rift) in rifts {
        let edit = plan.edit_record(doc, rift.anchor)?;
        edit.set_scalar(&[keys::OWNER], NULL_ID.to_string())?;
        edit.set_scalar(&[STATION], NULL_ID.to_string())?;
    }
    Ok(())
}

/// The astral rifts in system `system`, whose entry is `node`: those it stands at the origin of and
/// those its list names.
pub(crate) fn in_system(
    doc: &Document,
    system: u32,
    node: &Node,
    src: &[u8],
) -> Result<Vec<Dead>, OpError> {
    let mut rifts: Vec<Dead> = live_where(
        doc,
        Table::Rift,
        |_| true,
        |rift, src| read::origin(rift, src) == Some(system),
    )?
    .into_iter()
    .map(|(id, rift)| (Table::Rift, id, rift.anchor))
    .collect();
    for id in some_ids(node, keys::ASTRAL_RIFTS, src) {
        if let Some(rift) = live(doc, Table::Rift, id)?
            && !rifts.iter().any(|taken| taken.1 == id)
        {
            rifts.push((Table::Rift, id, rift.anchor));
        }
    }
    Ok(rifts)
}

/// Bring back the fleets exploring `rifts`, which go with system `system`, but those `going`.
pub(crate) fn send_back(
    plan: &mut Plan,
    s: &Session,
    rifts: &[Dead],
    going: &[u32],
    system: u32,
) -> Result<(), OpError> {
    let mut back = Vec::new();
    for &(_, rift, _) in rifts {
        let explorer = live(&s.doc, Table::Rift, rift)?
            .filter(|rift| explored(&rift.node, rift.src))
            .and_then(|rift| some_id(&rift.node, keys::EXPLORER_FLEET, rift.src));
        back.extend(explorer.filter(|fleet| !going.contains(fleet)));
    }
    bring_back(plan, s, &back, Some(system))
}
