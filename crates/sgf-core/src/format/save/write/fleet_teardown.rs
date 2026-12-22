//! What goes with a fleet besides its own record and its ships': its template, the armies and
//! the colonies aboard, the leaders of ships and armies, and its place in its owner's lists.

use std::collections::BTreeMap;

use crate::NULL_ID;
use crate::cst::Node;
use crate::document::Document;
use crate::format::save::galaxy::fleets::position;
use crate::format::save::system_statement;
use crate::format::save::write::fleets::fleet_owners;
use crate::format::save::write::id_list::{Emptied, unlist, unlist_in};
use crate::format::save::write::leaders::{drop_leaders, leaders, ship_leaders};
use crate::format::save::write::restore::{
    Found, IdLines, Saved, country_edit, live, live_where, tombstone_all,
};
use crate::format::save::write::teardown::{Teardown, some_id, unlist_fleet};
use crate::keys;
use crate::ops::{Edit, OpError, Plan, SavedTable};
use crate::overlay::Anchor;
use crate::projections::read;
use crate::session::Session;

/// A row a deletion makes a tombstone: its table, id and statement.
pub(crate) type Dead = (SavedTable, u32, Anchor);

/// What goes with fleets that go.
pub(crate) struct FleetTeardown {
    /// The country owning each fleet.
    owners: BTreeMap<u32, u32>,
    /// Every ship that goes.
    pub(crate) ships: Vec<u32>,
    /// Each fleet's template, with the fleet's owner, whose `fleet_template_manager` lists it.
    templates: Vec<(Dead, Option<u32>)>,
    /// The armies aboard the ships, each with its owner.
    carried: Vec<(Dead, Option<u32>)>,
    /// The colonies aboard the ships, as every arkship has one.
    colonies: Vec<Teardown>,
    /// The leaders of the ships and of those armies, each with its statement and country.
    leaders: Vec<(u32, Anchor, Option<u32>)>,
}

impl FleetTeardown {
    /// What goes with `fleets` and `ships`, theirs and any others that go, but the armies
    /// of `colonies_armies`, which go with their colonies.
    pub(crate) fn read(
        s: &Session,
        fleets: &[u32],
        ships: Vec<u32>,
        colonies_armies: &[u32],
    ) -> Result<Self, OpError> {
        let doc = &s.doc;
        let owners: BTreeMap<u32, u32> = fleet_owners(s, fleets)?.into_iter().collect();
        let mut templates = Vec::new();
        for &fleet in fleets {
            if let Some((id, anchor)) = template(doc, fleet)? {
                let dead = (SavedTable::FleetTemplate, id, anchor);
                templates.push((dead, owners.get(&fleet).copied()));
            }
        }
        let mut colonies = Vec::new();
        for &ship in &ships {
            let fleet = live(doc, SavedTable::Ship, ship)?
                .and_then(|found| some_id(&found.node, keys::FLEET, found.src));
            let owner = fleet.and_then(|fleet| owners.get(&fleet).copied());
            colonies.extend(Teardown::aboard(doc, ship, owner)?);
        }
        let mut theirs = colonies_armies.to_vec();
        theirs.extend(colonies.iter().flat_map(|colony| &colony.armies));
        let carried = carried(doc, &ships, &theirs)?;
        let mut led = ship_leaders(doc, &ships)?;
        for &((_, army, _), _) in &carried {
            if let Some(found) = live(doc, SavedTable::Army, army)? {
                led.extend(some_id(&found.node, keys::LEADER, found.src));
            }
        }
        Ok(Self {
            owners,
            templates,
            carried,
            colonies,
            leaders: leaders(doc, &led)?,
            ships,
        })
    }

    pub(crate) fn owner(&self, fleet: u32) -> Option<u32> {
        self.owners.get(&fleet).copied()
    }

    pub(crate) fn army_count(&self) -> usize {
        self.carried.len()
    }

    pub(crate) fn colony_count(&self) -> usize {
        self.colonies.len()
    }

    /// The colonies aboard, which their system lists in `ship_colonies`.
    pub(crate) fn colonies(&self) -> Vec<u32> {
        self.colonies.iter().map(|colony| colony.colony).collect()
    }

    pub(crate) fn leader_count(&self) -> usize {
        self.leaders.len()
    }

    /// Whether leader `leader` goes, of a ship or of an army aboard one.
    pub(crate) fn takes_leader(&self, leader: u32) -> bool {
        self.leaders.iter().any(|&(id, _, _)| id == leader)
    }

    /// Tombstone the templates, armies, colonies and leaders, and take them and the fleets out
    /// of the countries' lists. The fleets' and ships' own tombstones are the caller's.
    pub(crate) fn write(
        &self,
        plan: &mut Plan,
        s: &Session,
        saved: &mut Saved,
    ) -> Result<(), OpError> {
        let doc = &s.doc;
        for (&fleet, &owner) in &self.owners {
            unlist_fleet(country_edit(plan, doc, saved, owner)?, fleet)?;
        }
        for &(dead, _) in &self.templates {
            tombstone_all(plan, doc, saved, &[dead])?;
        }
        for (owner, ids) in by_owner(&self.templates) {
            unlist_templates(country_edit(plan, doc, saved, owner)?, &ids)?;
        }
        for &(dead, owner) in &self.carried {
            tombstone_all(plan, doc, saved, &[dead])?;
            if let Some(owner) = owner {
                let edit = country_edit(plan, doc, saved, owner)?;
                unlist(edit, keys::OWNED_ARMIES, &[dead.1], Emptied::Keep)?;
            }
        }
        let going = self.colonies();
        for colony in &self.colonies {
            colony.write_dependents(plan, s, saved, &going)?;
        }
        drop_leaders(plan, s, saved, &self.leaders)
    }
}

/// The ids of `rows`, by the country owning them.
fn by_owner(rows: &[(Dead, Option<u32>)]) -> BTreeMap<u32, Vec<u32>> {
    let mut owned: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for &((_, id, _), owner) in rows {
        if let Some(owner) = owner {
            owned.entry(owner).or_default().push(id);
        }
    }
    owned
}

/// The template of fleet `fleet`, when the template names the fleet back: a save can hold a
/// fleet naming a template that is another's.
fn template(doc: &Document, fleet: u32) -> Result<Option<(u32, Anchor)>, OpError> {
    let Some(found) = live(doc, SavedTable::Fleet, fleet)? else {
        return Ok(None);
    };
    let Some(id) = some_id(&found.node, keys::FLEET_TEMPLATE, found.src) else {
        return Ok(None);
    };
    let template = live(doc, SavedTable::FleetTemplate, id)?
        .filter(|t| read::scalar_u32(&t.node, keys::FLEET, t.src) == Some(fleet));
    Ok(template.map(|t| (id, t.anchor)))
}

/// Take `templates` out of the country's `fleet_template_manager`, whose list goes with the
/// last of them, as the game writes no empty one.
fn unlist_templates(edit: &mut Edit, templates: &[u32]) -> Result<(), OpError> {
    let list = edit
        .entity()?
        .find(keys::FLEET_TEMPLATE_MANAGER, &edit.buf)
        .and_then(|manager| manager.find(keys::FLEET_TEMPLATE, &edit.buf))
        .cloned();
    if let Some(list) = list {
        unlist_in(edit, &list, templates, Emptied::Drop);
    }
    Ok(())
}

/// The armies aboard `ships`, a transport carrying one, but those in `colonies_armies`, each
/// with its owner.
fn carried(
    doc: &Document,
    ships: &[u32],
    colonies_armies: &[u32],
) -> Result<Vec<(Dead, Option<u32>)>, OpError> {
    let mut carried = Vec::new();
    for &ship in ships {
        let Some(army) = live(doc, SavedTable::Ship, ship)?
            .and_then(|found| some_id(&found.node, keys::ARMY, found.src))
            .filter(|army| !colonies_armies.contains(army))
        else {
            continue;
        };
        if let Some(found) = live(doc, SavedTable::Army, army)? {
            let owner = some_id(&found.node, keys::OWNER, found.src);
            carried.push(((SavedTable::Army, army, found.anchor), owner));
        }
    }
    Ok(carried)
}

/// Take `fleets`, and the ships and the colonies `aboard` them, out of the lists of the systems
/// the fleets stand in. The lists of system `but` are left to a caller that writes them itself.
pub(crate) fn leave_systems(
    plan: &mut Plan,
    s: &Session,
    saved: &mut Saved,
    fleets: &[u32],
    (ships, colonies): (&[u32], &[u32]),
    but: Option<u32>,
) -> Result<(), OpError> {
    let doc = &s.doc;
    let mut standing: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for &fleet in fleets {
        if let Some((system, _)) = position(doc, fleet)
            && Some(system) != but
            && s.graph.systems.contains_key(&system)
        {
            standing.entry(system).or_default().push(fleet);
        }
    }
    for (system, fleets) in standing {
        let anchor = system_statement(doc, system).ok_or(OpError::UnknownSystem(system))?;
        saved.keep(doc, SavedTable::System, system, anchor)?;
        let edit = plan.edit(doc, system)?;
        unlist(edit, keys::FLEET_PRESENCE, &fleets, Emptied::Drop)?;
        unlist(edit, keys::AURA_PRESENCE, ships, Emptied::Drop)?;
        unlist(edit, keys::FTL_INHIBITOR_PRESENCE, ships, Emptied::Drop)?;
        unlist(edit, keys::SHIP_COLONIES, colonies, Emptied::Drop)?;
    }
    Ok(())
}

/// The ships among `dead`.
pub(crate) fn ships_of<'d>(dead: impl IntoIterator<Item = &'d Dead>) -> Vec<u32> {
    dead.into_iter()
        .filter(|(table, _, _)| *table == SavedTable::Ship)
        .map(|&(_, id, _)| id)
        .collect()
}

/// The `status` of an astral rift no fleet explores, whatever chapters are behind it.
const WAITING: &str = "waiting_for_explorer";
/// The statuses of an astral rift a fleet is exploring.
const EXPLORING: [&str; 2] = ["in_progress", "event_choice"];

/// Write the null id over fleet `fleet` in the dig site it excavates and the astral rift it
/// explores. A rift it was still exploring keeps its progress and waits for another explorer.
pub(crate) fn leave_sites(
    plan: &mut Plan,
    s: &Session,
    saved: &mut Saved,
    fleet: u32,
) -> Result<bool, OpError> {
    let doc = &s.doc;
    let mut left = false;
    for (table, section, rows, key) in [
        (
            SavedTable::DigSite,
            keys::ARCHAEOLOGICAL_SITES,
            keys::SITES,
            keys::EXCAVATOR_FLEET,
        ),
        (
            SavedTable::AstralRift,
            keys::ASTRAL_RIFTS,
            keys::RIFTS,
            keys::EXPLORER_FLEET,
        ),
    ] {
        let lines = IdLines::new(key, &[fleet]);
        let named: Vec<(u32, Found<'_>)> = live_where(
            doc,
            table,
            doc.inner_index(section)?,
            rows,
            |bytes| lines.found_in(bytes),
            |row, src| read::scalar_u32(row, key, src) == Some(fleet),
        )?;
        for (id, found) in named {
            saved.keep(doc, table, id, found.anchor)?;
            let edit = plan.edit_record(doc, found.anchor)?;
            edit.set_scalar(&[key], NULL_ID.to_string())?;
            if table == SavedTable::AstralRift && explored(&found.node, found.src) {
                stop_exploring(edit)?;
            }
            left = true;
        }
    }
    Ok(left)
}

/// Whether a fleet is exploring astral rift `rift`.
pub(crate) fn explored(rift: &Node, src: &[u8]) -> bool {
    read::scalar(rift, keys::STATUS, src).is_some_and(|status| EXPLORING.contains(&status))
}

/// Take the leader and the country off an astral rift, which waits for another explorer. Its
/// `explorer_fleet` is the caller's.
pub(crate) fn stop_exploring(edit: &mut Edit) -> Result<(), OpError> {
    edit.set_scalar(&[keys::LEADER], NULL_ID.to_string())?;
    edit.set_scalar(&[keys::EXPLORER], NULL_ID.to_string())?;
    edit.set_scalar(&[keys::STATUS], WAITING.to_owned())
}

/// The waystation networks, which no op but a deletion writes, listing one of `starbases`.
pub(crate) fn networks(doc: &Document, starbases: &[u32]) -> Result<Vec<(u32, Anchor)>, OpError> {
    if starbases.is_empty() {
        return Ok(Vec::new());
    }
    let rows = live_where(
        doc,
        SavedTable::WaystationNetwork,
        Some(doc.index()),
        keys::WAYSTATION_NETWORKS,
        |_| true,
        |network, src| {
            read::ids(network, keys::WAYSTATIONS, src)
                .iter()
                .any(|id| starbases.contains(id))
        },
    )?;
    Ok(rows.into_iter().map(|(id, row)| (id, row.anchor)).collect())
}

/// Take `starbases` out of each of `networks`.
pub(crate) fn leave_networks(
    plan: &mut Plan,
    doc: &Document,
    saved: &mut Saved,
    networks: &[(u32, Anchor)],
    starbases: &[u32],
) -> Result<(), OpError> {
    for &(id, anchor) in networks {
        saved.keep(doc, SavedTable::WaystationNetwork, id, anchor)?;
        let edit = plan.edit_record(doc, anchor)?;
        unlist(edit, keys::WAYSTATIONS, starbases, Emptied::Keep)?;
    }
    Ok(())
}
