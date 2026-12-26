//! Where a system lists the fleets standing in it: the fleets, those of their ships that have an
//! aura or stop other fleets passing through, and the colonies aboard.

use std::collections::BTreeMap;

use crate::document::Document;
use crate::format::save::added::rows_containing;
use crate::format::save::galaxy::fleets::position;
use crate::format::save::read::colony::colony_of;
use crate::format::save::read::table_rows::{live, some_ids};
use crate::format::save::write::id_list::{List, append, held, unlist};
use crate::format::save::write::lists;
use crate::format::save::write::lists::system::{
    AURA_PRESENCE, FLEET_PRESENCE, FTL_INHIBITOR_PRESENCE, SHIP_COLONIES,
};
use crate::keys;
use crate::ops::{Edit, OpError, Plan};
use crate::session::Session;
use crate::validate::links::Table;

/// Fleets with what a system lists beside them.
#[derive(Clone, Default)]
pub(crate) struct Presence {
    pub(crate) fleets: Vec<u32>,
    /// The ships, of which a system lists those with an aura and those that stop fleets.
    pub(crate) ships: Vec<u32>,
    /// The colonies aboard.
    pub(crate) colonies: Vec<u32>,
}

/// What a system's lists hold of a [`Presence`].
#[derive(Default)]
pub(crate) struct Listed {
    pub(crate) fleets: Vec<u32>,
    pub(crate) auras: Vec<u32>,
    pub(crate) inhibitors: Vec<u32>,
    pub(crate) colonies: Vec<u32>,
}

impl Presence {
    /// `fleets` with their ships and the colonies aboard.
    pub(crate) fn of(doc: &Document, fleets: &[u32]) -> Result<Self, OpError> {
        let mut ships = Vec::new();
        let mut colonies = Vec::new();
        for &fleet in fleets {
            let Some(found) = live(doc, Table::Fleet, fleet)? else {
                continue;
            };
            for ship in some_ids(&found.node, keys::SHIPS, found.src) {
                ships.push(ship);
                if let Some(ship) = live(doc, Table::Ship, ship)? {
                    colonies.extend(colony_of(doc, &ship.node, ship.src));
                }
            }
        }
        Ok(Self {
            fleets: fleets.to_vec(),
            ships,
            colonies,
        })
    }

    /// Take them out of the lists of the system `edit` edits. Returns what it listed.
    pub(crate) fn leave(&self, edit: &mut Edit) -> Result<Listed, OpError> {
        let mut take = |list: &List, ids: &[u32]| -> Result<Vec<u32>, OpError> {
            let mut here = held(edit, list)?;
            here.retain(|id| ids.contains(id));
            unlist(edit, list, &here)?;
            Ok(here)
        };
        Ok(Listed {
            fleets: take(&FLEET_PRESENCE, &self.fleets)?,
            auras: take(&AURA_PRESENCE, &self.ships)?,
            inhibitors: take(&FTL_INHIBITOR_PRESENCE, &self.ships)?,
            colonies: take(&SHIP_COLONIES, &self.colonies)?,
        })
    }

    /// Take them, who go, out of the lists of the systems the fleets stand in and out of the
    /// `incoming_merges` of the fleets that wait for them. The lists of system `but` are left to a
    /// caller that writes them itself.
    pub(crate) fn go(&self, plan: &mut Plan, s: &Session, but: Option<u32>) -> Result<(), OpError> {
        let doc = &s.doc;
        let mut standing: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        for &fleet in &self.fleets {
            if let Some((system, _)) = position(doc, fleet)
                && Some(system) != but
                && s.graph.systems.contains_key(&system)
            {
                standing.entry(system).or_default().push(fleet);
            }
        }
        for (system, fleets) in standing {
            let here = Self {
                fleets,
                ..self.clone()
            };
            here.leave(plan.edit(doc, system)?)?;
        }
        leave_merges(plan, doc, &self.fleets)
    }
}

impl Listed {
    /// Put them last in the lists of the system `edit` edits.
    pub(crate) fn join(&self, edit: &mut Edit) -> Result<(), OpError> {
        append(edit, &FLEET_PRESENCE, &self.fleets)?;
        append(edit, &AURA_PRESENCE, &self.auras)?;
        append(edit, &FTL_INHIBITOR_PRESENCE, &self.inhibitors)?;
        append(edit, &SHIP_COLONIES, &self.colonies)
    }
}

/// Take `fleets` out of the `incoming_merges` of the fleets that stay.
fn leave_merges(plan: &mut Plan, doc: &Document, fleets: &[u32]) -> Result<(), OpError> {
    if fleets.is_empty() {
        return Ok(());
    }
    let key = format!("\t{}=", keys::INCOMING_MERGES);
    for waiting in rows_containing(doc, Table::Fleet, key.as_bytes())? {
        let coming = some_ids(&waiting.node, keys::INCOMING_MERGES, waiting.src);
        if !fleets.contains(&waiting.id) && coming.iter().any(|fleet| fleets.contains(fleet)) {
            let edit = plan.edit_record(doc, waiting.anchor)?;
            unlist(edit, &lists::other::INCOMING_MERGES, fleets)?;
        }
    }
    Ok(())
}
