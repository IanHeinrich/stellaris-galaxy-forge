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

use crate::NULL_ID;
use crate::document::Document;
use crate::entity::views::EntityKind;
use crate::format::save::added::{Table, rows, rows_where};
use crate::format::save::galaxy::fleets::position;
use crate::format::save::write::fleet_teardown::{
    FleetTeardown, leave_networks, leave_sites, networks,
};
use crate::format::save::write::fleets::named_fleet;
use crate::format::save::write::id_list::{Emptied, items, unlist};
use crate::format::save::write::place::{self, insert_key};
use crate::format::save::write::restore::{
    IdLines, Saved, country_edit, live, live_where, tombstone_all,
};
use crate::format::save::write::system_kept::{CAPITAL, carries_capital};
use crate::format::save::write::teardown::{StarbaseTeardown, fleet_records, some_id};
use crate::format::save::{planet_system, system_statement};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::with_parts;
use crate::ops::{Edit, OpError, Plan, Planned, SavedTable, Subject};
use crate::projections::read;
use crate::session::Session;

pub(crate) fn plan_delete(plan: &mut Plan, s: &Session, fleet: u32) -> Result<Planned, OpError> {
    let doc = &s.doc;
    let found = live(doc, SavedTable::Fleet, fleet)?.ok_or(OpError::UnknownEntity {
        table: SavedTable::Fleet,
        id: fleet,
    })?;
    let starbase = StarbaseTeardown::of_fleet(doc, fleet)?;
    if let Some(starbase) = &starbase
        && carries_capital(doc, starbase)?
    {
        return Err(OpError::FleetKept {
            fleet,
            reason: Message::new(CAPITAL),
        });
    }
    let dead = match &starbase {
        Some(starbase) => starbase.dead.clone(),
        None => fleet_records(doc, fleet)?,
    };
    let ships: Vec<u32> = dead
        .iter()
        .filter(|(table, _, _)| *table == SavedTable::Ship)
        .map(|&(_, id, _)| id)
        .collect();
    let going = FleetTeardown::read(s, &[fleet], ships, &[])?;

    let mut saved = Saved::default();
    tombstone_all(plan, doc, &mut saved, &dead)?;
    going.write(plan, s, &mut saved)?;
    leave_sites(plan, s, &mut saved, fleet)?;
    leave_system(plan, s, &mut saved, fleet, &going)?;
    leave_bodies(plan, doc, &mut saved, fleet)?;
    leave_rifts(plan, doc, &mut saved, fleet)?;
    if let Some(starbase) = &starbase {
        let ids = [starbase.starbase];
        leave_starbases(plan, doc, &mut saved, ids[0], going.owner(fleet))?;
        leave_networks(plan, doc, &mut saved, &networks(doc, &ids)?, &ids)?;
    }

    let named = named_fleet(&found.node, found.src, fleet);
    let ships = going.ships.len();
    let parts: Vec<Message> = [
        (usize::from(starbase.is_some()), "counts.starbase"),
        (if ships > 1 { ships } else { 0 }, "counts.ship"),
        (going.colony_count(), "counts.colony"),
        (going.army_count(), "counts.army"),
        (going.leader_count(), "counts.leader"),
    ]
    .into_iter()
    .filter(|&(n, _)| n > 0)
    .map(|(n, key)| Message::new(key).count(n))
    .collect();
    Ok(Planned {
        description: with_parts(Message::new("ops.deleted").arg("what", &named), parts),
        inverse: saved.inverse(Message::new("ops.restored").arg("what", named)),
    })
}

/// Take the fleet, its ships and the colonies aboard out of the lists of the system the fleet
/// stands in.
fn leave_system(
    plan: &mut Plan,
    s: &Session,
    saved: &mut Saved,
    fleet: u32,
    going: &FleetTeardown,
) -> Result<(), OpError> {
    let doc = &s.doc;
    let Some((system, _)) = position(doc, fleet) else {
        return Ok(());
    };
    let Some(anchor) = system_statement(doc, system) else {
        return Ok(());
    };
    saved.keep(doc, SavedTable::System, system, anchor)?;
    let edit = plan.edit(doc, system)?;
    unlist(edit, keys::FLEET_PRESENCE, &[fleet], Emptied::Drop)?;
    unlist(edit, keys::AURA_PRESENCE, &going.ships, Emptied::Drop)?;
    unlist(
        edit,
        keys::FTL_INHIBITOR_PRESENCE,
        &going.ships,
        Emptied::Drop,
    )?;
    unlist(edit, keys::SHIP_COLONIES, &going.colonies(), Emptied::Drop)?;
    Ok(())
}

/// Take the fleet's name off each body it is the starbase or the station of, wherever the
/// fleet stands now, and the controller it gave the body.
fn leave_bodies(
    plan: &mut Plan,
    doc: &Document,
    saved: &mut Saved,
    fleet: u32,
) -> Result<(), OpError> {
    const STATIONS: [&str; 2] = [keys::ORBITAL_DEFENCE, keys::SHIPCLASS_ORBITAL_STATION];
    let lines = STATIONS.map(|key| IdLines::new(key, &[fleet]));
    let bodies = rows_where(doc, Table::Entity(EntityKind::Planet), |bytes| {
        lines.iter().any(|lines| lines.found_in(bytes))
    })?;
    for body in bodies {
        let stations = STATIONS.map(|key| some_id(&body.node, key, body.src));
        if !stations.contains(&Some(fleet)) {
            continue;
        }
        let system = planet_system(&body.node, body.src, body.id)?;
        let kept = some_id(&body.node, keys::OWNER, body.src).is_some()
            || stations.into_iter().flatten().any(|id| id != fleet);
        let controller = some_id(&body.node, keys::CONTROLLER, body.src).filter(|_| !kept);
        saved.keep(doc, SavedTable::Planet, body.id, body.anchor)?;
        let edit = plan.edit_planet(doc, body.id, system)?;
        for (key, station) in STATIONS.into_iter().zip(stations) {
            if station == Some(fleet) {
                remove(edit, key)?;
            }
        }
        if let Some(country) = controller {
            remove(edit, keys::CONTROLLER)?;
            if live(doc, SavedTable::Country, country)?.is_some() {
                let edit = country_edit(plan, doc, saved, country)?;
                unlist(edit, keys::CONTROLLED_PLANETS, &[body.id], Emptied::Keep)?;
            }
        }
    }
    Ok(())
}

/// Leave each astral rift the fleet is the station of with no station and no owner, who holds
/// a rift only through its station.
fn leave_rifts(
    plan: &mut Plan,
    doc: &Document,
    saved: &mut Saved,
    fleet: u32,
) -> Result<(), OpError> {
    const STATION: &str = keys::SHIPCLASS_ORBITAL_STATION;
    let lines = IdLines::new(STATION, &[fleet]);
    let rifts = live_where(
        doc,
        SavedTable::AstralRift,
        doc.inner_index(keys::ASTRAL_RIFTS)?,
        keys::RIFTS,
        |bytes| lines.found_in(bytes),
        |rift, src| some_id(rift, STATION, src) == Some(fleet),
    )?;
    for (id, rift) in rifts {
        saved.keep(doc, SavedTable::AstralRift, id, rift.anchor)?;
        let edit = plan.edit_record(doc, rift.anchor)?;
        edit.set_scalar(&[keys::OWNER], NULL_ID.to_string())?;
        edit.set_scalar(&[STATION], NULL_ID.to_string())?;
    }
    Ok(())
}

fn remove(edit: &mut Edit, key: &str) -> Result<(), OpError> {
    if let Some(span) = edit.entity()?.find(key, &edit.buf).map(|node| node.span()) {
        edit.bytes().remove_statement(span);
    }
    Ok(())
}

/// Take starbase `starbase`, owned by `owner`, out of each system listing it. The first place
/// of a system's `starbases` is its owner's, held by the null id when it has none, so the
/// starbase standing there leaves the null id and the system its `previous_owner`.
fn leave_starbases(
    plan: &mut Plan,
    doc: &Document,
    saved: &mut Saved,
    starbase: u32,
    owner: Option<u32>,
) -> Result<(), OpError> {
    for system in rows(doc, Table::Entity(EntityKind::System))? {
        let starbases = read::ids(&system.node, keys::STARBASES, system.src);
        if !starbases.contains(&starbase) {
            continue;
        }
        saved.keep(doc, SavedTable::System, system.id, system.anchor)?;
        let edit = plan.edit(doc, system.id)?;
        if starbases.first() != Some(&starbase) {
            unlist(edit, keys::STARBASES, &[starbase], Emptied::Null)?;
            continue;
        }
        let first = edit
            .entity()?
            .find(keys::STARBASES, &edit.buf)
            .and_then(|list| items(edit, list).first().map(|&(_, span)| span));
        if let Some(span) = first {
            edit.replace_span(span, NULL_ID.to_string());
        }
        let Some(owner) = owner else { continue };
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
