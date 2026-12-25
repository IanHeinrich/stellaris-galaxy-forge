//! `DeleteFleet`, which inverts to `RestoreEntities`.
//!
//! A fleet goes as [`super::delete_system`] takes one in the system it deletes: the fleet, its
//! ships, its template, the armies aboard and the leaders of both as tombstones, out of their
//! countries' lists and the system's. A colony aboard an arkship goes as `RemoveColony` takes
//! one. A starbase whose station is one of the ships goes too, as the game removes an outpost:
//! the system's place for it holds the null id and `previous_owner` its owner, and the body it
//! orbits loses `orbital_defence` and, unless a colony or another station keeps it, its
//! controller. A mining or research station's body is left the same way, and an astral rift's
//! station leaves the null id in the rift's `shipclass_orbital_station` and `owner`. An empire
//! left with no fleet, a guardian's country and the saved event targets naming the fleet stay:
//! the game removes such a country itself and lets the targets stand.

use std::collections::BTreeMap;

use crate::NULL_ID;
use crate::document::Document;
use crate::entity::views::EntityKind;
use crate::format::save::added::{Table, rows, rows_where};
use crate::format::save::planet_system;
use crate::format::save::write::fleet_teardown::{
    Dead, FleetTeardown, leave_networks, leave_sites, leave_systems, networks, ships_of,
};
use crate::format::save::write::fleets::named_fleet;
use crate::format::save::write::id_list::{Emptied, items, unlist};
use crate::format::save::write::place::{self, insert_key};
use crate::format::save::write::restore::{
    IdLines, Saved, country_edit, is_live, live, live_where, tombstone_all,
};
use crate::format::save::write::system_kept::{CAPITAL, carries_capital};
use crate::format::save::write::teardown::{StarbaseTeardown, fleet_records, some_id};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::with_parts;
use crate::ops::{Edit, OpError, Plan, Planned, SavedTable, Subject};
use crate::projections::read;
use crate::session::Session;

/// A save fleet deleted as `DeleteSystem` takes one in its system: the fleet, its ships, its
/// template, the armies aboard and the leaders of both become tombstones, and leave their
/// countries' lists. A colony aboard goes as `RemoveColony` takes one. The fleet leaves its
/// system's `fleet_presence`, its ships `aura_presence` and `ftl_inhibitor_presence` and the colony
/// `ship_colonies`, and a dig site or an astral rift it works holds no fleet, a rift still being
/// explored keeping its progress for the next explorer. A starbase whose station is one of the
/// ships goes too, with its queues, as the game removes an outpost: out of waystation networks and
/// out of the system's `starbases`, where the first place holds the null id and `previous_owner`
/// its owner. A body the fleet was the station or the starbase of loses `orbital_defence` or
/// `shipclass_orbital_station` and, when it has no colony and no other station, its controller. A
/// leader who goes leaves what `RemoveLeader` takes one from. An astral rift it was the station of
/// loses its station and its owner. The owner, a guardian's country included, other fleets' orders,
/// those orbiting the starbase and saved event targets are left for the game.
pub(crate) fn plan_delete(plan: &mut Plan, s: &Session, fleet: u32) -> Result<Planned, OpError> {
    let doc = &s.doc;
    let found = live(doc, SavedTable::Fleet, fleet)?.ok_or(OpError::UnknownEntity {
        table: SavedTable::Fleet,
        id: fleet,
    })?;
    let going = FleetDeletion::read(s, vec![fleet], &[])?;
    if going.carries_capital(doc)? {
        return Err(OpError::FleetKept {
            fleet,
            reason: Message::new(CAPITAL),
        });
    }
    let mut saved = Saved::default();
    going.write(plan, s, &mut saved)?;

    let named = named_fleet(&found.node, found.src, fleet);
    let ships = going.with.ships.len();
    let mut parts = counts([
        (going.starbase_count(), "counts.starbase"),
        (if ships > 1 { ships } else { 0 }, "counts.ship"),
    ]);
    parts.extend(going.aboard());
    Ok(Planned {
        description: with_parts(Message::new("ops.deleted").arg("what", &named), parts),
        inverse: saved.inverse(Message::new("ops.restored").arg("what", named)),
    })
}

/// Fleets a deletion takes at once, with what goes with them.
pub(crate) struct FleetDeletion {
    pub(crate) fleets: Vec<u32>,
    /// The starbases whose stations are among their ships, each with its fleet.
    starbases: Vec<(u32, StarbaseTeardown)>,
    /// The fleets, their ships and the starbases with their queues.
    dead: Vec<Dead>,
    pub(crate) with: FleetTeardown,
}

impl FleetDeletion {
    /// What goes with `fleets`, but the armies of `colonies_armies`, which go with their
    /// colonies.
    pub(crate) fn read(
        s: &Session,
        fleets: Vec<u32>,
        colonies_armies: &[u32],
    ) -> Result<Self, OpError> {
        let doc = &s.doc;
        let mut starbases = Vec::new();
        let mut dead = Vec::new();
        for &fleet in &fleets {
            match StarbaseTeardown::of_fleet(doc, fleet)? {
                Some(starbase) => {
                    dead.extend_from_slice(&starbase.dead);
                    starbases.push((fleet, starbase));
                }
                None => dead.extend(fleet_records(doc, fleet)?),
            }
        }
        Ok(Self {
            with: FleetTeardown::read(s, &fleets, ships_of(&dead), colonies_armies)?,
            fleets,
            starbases,
            dead,
        })
    }

    /// Whether an empire's capital is aboard one of the starbases.
    pub(crate) fn carries_capital(&self, doc: &Document) -> Result<bool, OpError> {
        for (_, starbase) in &self.starbases {
            if carries_capital(doc, starbase)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(crate) fn starbase_count(&self) -> usize {
        self.starbases.len()
    }

    /// The colonies, armies and leaders that go, for the description.
    pub(crate) fn aboard(&self) -> Vec<Message> {
        counts([
            (self.with.colony_count(), "counts.colony"),
            (self.with.army_count(), "counts.army"),
            (self.with.leader_count(), "counts.leader"),
        ])
    }

    /// Write the deletion. Returns the bodies whose controller went with their station.
    pub(crate) fn write(
        &self,
        plan: &mut Plan,
        s: &Session,
        saved: &mut Saved,
    ) -> Result<Vec<u32>, OpError> {
        let aboard = (self.with.ships.as_slice(), &*self.with.colonies());
        leave_systems(plan, s, saved, &self.fleets, aboard, None)?;
        self.write_beside(plan, s, saved, None)
    }

    /// [`Self::write`] but for the lists of the systems the fleets stand in, which the caller
    /// writes. The system of a starbase keeps its owner as `previous_owner`, unless that is
    /// `country`, which goes too.
    pub(crate) fn write_beside(
        &self,
        plan: &mut Plan,
        s: &Session,
        saved: &mut Saved,
        country: Option<u32>,
    ) -> Result<Vec<u32>, OpError> {
        let doc = &s.doc;
        tombstone_all(plan, doc, saved, &self.dead)?;
        self.with.write(plan, s, saved)?;
        for &fleet in &self.fleets {
            leave_sites(plan, s, saved, fleet)?;
        }
        let freed = leave_bodies(plan, doc, saved, &self.fleets, &[])?;
        leave_rifts(plan, doc, saved, &self.fleets)?;
        let owned: BTreeMap<u32, Option<u32>> = self
            .starbases
            .iter()
            .map(|(fleet, starbase)| {
                let owner = self.with.owner(*fleet).filter(|&id| Some(id) != country);
                (starbase.starbase, owner)
            })
            .collect();
        leave_starbases(plan, doc, saved, &owned, None)?;
        let ids: Vec<u32> = owned.into_keys().collect();
        leave_networks(plan, doc, saved, &networks(doc, &ids)?, &ids)?;
        Ok(freed)
    }
}

/// A message counting each of `parts` there is one of.
pub(crate) fn counts<const N: usize>(parts: [(usize, &'static str); N]) -> Vec<Message> {
    parts
        .into_iter()
        .filter(|&(n, _)| n > 0)
        .map(|(n, key)| Message::new(key).count(n))
        .collect()
}

/// Take the names of `fleets` off each body one is the starbase or the station of, wherever the
/// fleet stands now, and the controller it gave the body. The bodies of `but` are left to a
/// caller that deletes them. Returns the bodies left with no controller.
pub(crate) fn leave_bodies(
    plan: &mut Plan,
    doc: &Document,
    saved: &mut Saved,
    fleets: &[u32],
    but: &[u32],
) -> Result<Vec<u32>, OpError> {
    const STATIONS: [&str; 2] = [keys::ORBITAL_DEFENCE, keys::SHIPCLASS_ORBITAL_STATION];
    let goes = |station: Option<u32>| station.is_some_and(|id| fleets.contains(&id));
    let lines = STATIONS.map(|key| IdLines::new(key, fleets));
    let bodies = rows_where(doc, Table::Entity(EntityKind::Planet), |bytes| {
        lines.iter().any(|lines| lines.found_in(bytes))
    })?;
    let mut freed = Vec::new();
    for body in bodies {
        let stations = STATIONS.map(|key| some_id(&body.node, key, body.src));
        if but.contains(&body.id) || !stations.into_iter().any(goes) {
            continue;
        }
        let system = planet_system(&body.node, body.src, body.id)?;
        let kept = some_id(&body.node, keys::OWNER, body.src).is_some()
            || stations.into_iter().flatten().any(|id| !goes(Some(id)));
        let controller = some_id(&body.node, keys::CONTROLLER, body.src).filter(|_| !kept);
        saved.keep(doc, SavedTable::Planet, body.id, body.anchor)?;
        let edit = plan.edit_planet(doc, body.id, system)?;
        for (key, station) in STATIONS.into_iter().zip(stations) {
            if goes(station) {
                remove(edit, key)?;
            }
        }
        if let Some(country) = controller {
            remove(edit, keys::CONTROLLER)?;
            freed.push(body.id);
            if is_live(doc, SavedTable::Country, country)? {
                let edit = country_edit(plan, doc, saved, country)?;
                unlist(edit, keys::CONTROLLED_PLANETS, &[body.id], Emptied::Keep)?;
            }
        }
    }
    Ok(freed)
}

/// Leave each astral rift one of `fleets` is the station of with no station and no owner, who
/// holds a rift only through its station.
pub(crate) fn leave_rifts(
    plan: &mut Plan,
    doc: &Document,
    saved: &mut Saved,
    fleets: &[u32],
) -> Result<(), OpError> {
    const STATION: &str = keys::SHIPCLASS_ORBITAL_STATION;
    let lines = IdLines::new(STATION, fleets);
    let rifts = live_where(
        doc,
        SavedTable::AstralRift,
        doc.inner_index(keys::ASTRAL_RIFTS)?,
        keys::RIFTS,
        |bytes| lines.found_in(bytes),
        |rift, src| some_id(rift, STATION, src).is_some_and(|id| fleets.contains(&id)),
    )?;
    for (id, rift) in rifts {
        saved.keep(doc, SavedTable::AstralRift, id, rift.anchor)?;
        let edit = plan.edit_record(doc, rift.anchor)?;
        edit.set_scalar(&[keys::OWNER], NULL_ID.to_string())?;
        edit.set_scalar(&[STATION], NULL_ID.to_string())?;
    }
    Ok(())
}

/// Take the statement `key` out, when there is one.
pub(crate) fn remove(edit: &mut Edit, key: &str) -> Result<(), OpError> {
    let span = edit.entity()?.find(key, &edit.buf).map(|node| node.span());
    if let Some(span) = span {
        edit.bytes().remove_statement(span);
    }
    Ok(())
}

/// Take the starbases `owned` holds, each with its owner, out of each system listing one but
/// `but`, which a caller deletes. The first place of a system's `starbases` is its owner's,
/// held by the null id when it has none, so the starbase standing there leaves the null id and
/// the system its `previous_owner`.
pub(crate) fn leave_starbases(
    plan: &mut Plan,
    doc: &Document,
    saved: &mut Saved,
    owned: &BTreeMap<u32, Option<u32>>,
    but: Option<u32>,
) -> Result<(), OpError> {
    if owned.is_empty() {
        return Ok(());
    }
    for system in rows(doc, Table::Entity(EntityKind::System))? {
        let starbases = read::ids(&system.node, keys::STARBASES, system.src);
        let (first, rest) = match starbases.split_first() {
            Some((first, rest)) => (owned.get(first), rest),
            None => continue,
        };
        let rest: Vec<u32> = rest
            .iter()
            .copied()
            .filter(|id| owned.contains_key(id))
            .collect();
        if Some(system.id) == but || (first.is_none() && rest.is_empty()) {
            continue;
        }
        saved.keep(doc, SavedTable::System, system.id, system.anchor)?;
        let edit = plan.edit(doc, system.id)?;
        unlist(edit, keys::STARBASES, &rest, Emptied::Keep)?;
        let Some(owner) = first else { continue };
        let place = edit
            .entity()?
            .find(keys::STARBASES, &edit.buf)
            .and_then(|list| items(edit, list).first().map(|&(_, span)| span));
        if let Some(span) = place {
            edit.replace_span(span, NULL_ID.to_string());
        }
        let Some(owner) = *owner else { continue };
        let previous = edit.entity()?.find(keys::PREVIOUS_OWNER, &edit.buf);
        match previous.is_some() {
            true => edit.set_scalar(&[keys::PREVIOUS_OWNER], owner.to_string())?,
            false => insert_key(edit, &[], &place::system::PREVIOUS_OWNER, |_| {
                format!("{}={owner}", keys::PREVIOUS_OWNER)
            })?,
        }
        plan.stale(Subject::System(system.id));
    }
    Ok(())
}
