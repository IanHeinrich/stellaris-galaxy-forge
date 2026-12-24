//! A colony taken down as the game's `destroy_colony` takes it, and a station at a deleted
//! body taken with it.

use std::collections::BTreeMap;

use crate::NULL_ID;
use crate::Span;
use crate::cst::Node;
use crate::document::Document;
use crate::emit::{Lines, inline};
use crate::entity::views::EntityKind;
use crate::format::save::added::{Table, rows_where};
use crate::format::save::write::fleet_teardown::{leave_systems, ships_of};
use crate::format::save::write::id_list::{Emptied, append, unlist};
use crate::format::save::write::place::{self, insert_key};
use crate::format::save::write::restore::{
    Found, IdLines, Saved, country_edit, live, tombstone_all,
};
use crate::format::save::{planet_statement, system_statement};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::with_parts;
use crate::ops::{Edit, OpError, Plan, SavedTable};
use crate::overlay::Anchor;
use crate::projections::read;
use crate::session::Session;

/// The level every orbital ring's starbase has, whatever its tier.
pub const ORBITAL_RING_LEVEL: &str = "starbase_level_orbital_ring";

/// Fleet `fleet` and its ships, as tombstones to write.
pub(crate) fn fleet_records(
    doc: &Document,
    fleet: u32,
) -> Result<Vec<(SavedTable, u32, Anchor)>, OpError> {
    let Some(found) = live(doc, SavedTable::Fleet, fleet)? else {
        return Ok(Vec::new());
    };
    let mut records = vec![(SavedTable::Fleet, fleet, found.anchor)];
    for ship in some_ids(&found.node, keys::SHIPS, found.src) {
        if let Some(ship_found) = live(doc, SavedTable::Ship, ship)? {
            records.push((SavedTable::Ship, ship, ship_found.anchor));
        }
    }
    Ok(records)
}

/// Queue `queue` and the construction items it lists, as tombstones to write, so that no
/// item is left in a dead queue.
fn queue_records(doc: &Document, queue: u32) -> Result<Vec<(SavedTable, u32, Anchor)>, OpError> {
    let Some(found) = live(doc, SavedTable::ConstructionQueue, queue)? else {
        return Ok(Vec::new());
    };
    let mut records = vec![(SavedTable::ConstructionQueue, queue, found.anchor)];
    for item in some_ids(&found.node, keys::ITEMS, found.src) {
        if let Some(item_found) = live(doc, SavedTable::ConstructionItem, item)? {
            records.push((SavedTable::ConstructionItem, item, item_found.anchor));
        }
    }
    Ok(records)
}

/// `node.<key>` as an id, `None` when it is missing or the null id.
pub(crate) fn some_id(node: &Node, key: &str, src: &[u8]) -> Option<u32> {
    read::scalar_u32(node, key, src).filter(|&id| id != NULL_ID)
}

/// `node.<key>` as a list of ids, the null id left out.
pub(crate) fn some_ids(node: &Node, key: &str, src: &[u8]) -> Vec<u32> {
    read::ids(node, key, src)
        .into_iter()
        .filter(|&id| id != NULL_ID)
        .collect()
}

/// A mining or research station at a deleted body: its fleet, which goes with the body.
pub(crate) struct Stationed {
    pub(crate) planet: u32,
    pub(crate) fleet: u32,
    /// The country the station makes the body's controller.
    pub(crate) controller: Option<u32>,
    /// The country whose `owned_fleets` lists the fleet, which need not be the controller:
    /// another empire's observation station watches a pre-FTL world.
    pub(crate) owner: Option<u32>,
    /// The fleet and its ships.
    pub(crate) dead: Vec<(SavedTable, u32, Anchor)>,
}

impl Stationed {
    /// Tombstone the fleet and its ships, take the fleet out of its owner's and the
    /// controller's `owned_fleets` and `sensor_range_fleets`, and the body out of the
    /// controller's `controlled_planets`. The system's
    /// `fleet_presence` is the caller's, which takes every station of a deletion out of it at
    /// once.
    pub(crate) fn write(
        &self,
        plan: &mut Plan,
        s: &Session,
        saved: &mut Saved,
    ) -> Result<(), OpError> {
        let doc = &s.doc;
        tombstone_all(plan, doc, saved, &self.dead)?;
        if let Some(owner) = self.owner.filter(|&owner| self.controller != Some(owner)) {
            unlist_fleet(country_edit(plan, doc, saved, owner)?, self.fleet)?;
        }
        if let Some(country) = self.controller {
            let edit = country_edit(plan, doc, saved, country)?;
            unlist_fleet(edit, self.fleet)?;
            unlist(
                edit,
                keys::CONTROLLED_PLANETS,
                &[self.planet],
                Emptied::Keep,
            )?;
        }
        Ok(())
    }
}

/// What a colony stands on, whose entity holds its `colony` key and its `build_queue`.
#[derive(Clone, Copy)]
enum Carrier {
    Planet {
        planet: u32,
        system: u32,
    },
    /// A ship, which goes with the colony.
    Ship,
}

/// A colony and everything that goes with it.
pub(crate) struct Teardown {
    carrier: Carrier,
    pub(crate) colony: u32,
    /// The owner, any other controller, and the owners of its armies: the countries whose
    /// lists name the colony, the planet, the armies or the ring.
    pub(crate) countries: Vec<u32>,
    /// The entities that become tombstones.
    pub(crate) dead: Vec<(SavedTable, u32, Anchor)>,
    /// The queues at the planet or ship of one of `countries`, left with no owner.
    pub(crate) orphaned: Vec<(u32, Anchor)>,
    pub(crate) pops: usize,
    pub(crate) armies: Vec<u32>,
    /// The orbital ring's starbase and fleet.
    pub(crate) ring: Option<(u32, u32)>,
}

impl Teardown {
    /// The colony on `planet` of `system`, whose entity is `node`, refused when the planet has
    /// no owner or an army of the colony is aboard a ship.
    pub(crate) fn read(
        s: &Session,
        planet: u32,
        system: u32,
        node: &Node,
        src: &[u8],
    ) -> Result<Self, OpError> {
        Self::read_in(s, planet, system, node, src, false)
    }

    /// [`Self::read`] for a colony whose whole system goes, which nothing refuses: an
    /// ownerless colony goes with nobody's lists.
    pub(crate) fn read_whole(
        s: &Session,
        planet: u32,
        system: u32,
        node: &Node,
        src: &[u8],
    ) -> Result<Self, OpError> {
        Self::read_in(s, planet, system, node, src, true)
    }

    fn read_in(
        s: &Session,
        planet: u32,
        system: u32,
        node: &Node,
        src: &[u8],
        whole: bool,
    ) -> Result<Self, OpError> {
        let doc = &s.doc;
        let refuse = |reason: Message| OpError::ColonyKept {
            body: planet,
            reason,
        };
        let colony = read::scalar_u32(node, keys::COLONY, src).ok_or(OpError::NoColony(planet))?;
        let owner = some_id(node, keys::OWNER, src);
        if owner.is_none() && !whole {
            return Err(refuse(Message::new("errors.reason.no_owner")));
        }
        let entity = live(doc, SavedTable::Colony, colony)?.ok_or_else(|| {
            refuse(Message::new("errors.reason.colony_missing").arg("colony", colony.to_string()))
        })?;
        if !whole {
            for army in some_ids(&entity.node, keys::ARMY, entity.src) {
                let aboard = live(doc, SavedTable::Army, army)?
                    .and_then(|army| some_id(&army.node, keys::SHIP, army.src));
                if aboard.is_some() {
                    return Err(refuse(Message::new("errors.reason.army_aboard")));
                }
            }
        }
        let holders = owner
            .into_iter()
            .chain(some_id(node, keys::CONTROLLER, src))
            .collect();
        let carrier = Carrier::Planet { planet, system };
        Self::of(doc, carrier, (node, src), (colony, &entity), holders)
    }

    /// The colony aboard ship `ship` of a fleet `owner` owns, as every arkship has one; `None`
    /// when the ship has none the save holds.
    pub(crate) fn aboard(
        doc: &Document,
        ship: u32,
        owner: Option<u32>,
    ) -> Result<Option<Self>, OpError> {
        let Some(ship) = live(doc, SavedTable::Ship, ship)? else {
            return Ok(None);
        };
        let Some(colony) = some_id(&ship.node, keys::COLONY, ship.src) else {
            return Ok(None);
        };
        let Some(entity) = live(doc, SavedTable::Colony, colony)? else {
            return Ok(None);
        };
        let holders = owner.into_iter().collect();
        let on = (&ship.node, ship.src);
        Self::of(doc, Carrier::Ship, on, (colony, &entity), holders).map(Some)
    }

    /// What goes with colony `colony`, whose carrier's entity is `node` and which `countries`
    /// hold.
    fn of(
        doc: &Document,
        carrier: Carrier,
        (node, src): (&Node, &[u8]),
        (colony, entity): (u32, &Found<'_>),
        mut countries: Vec<u32>,
    ) -> Result<Self, OpError> {
        let (col, csrc) = (&entity.node, entity.src);
        let mut dead = vec![(SavedTable::Colony, colony, entity.anchor)];
        let mut found = |table: SavedTable, ids: &[u32]| -> Result<Vec<Found<'_>>, OpError> {
            let mut out = Vec::new();
            for &id in ids {
                if let Some(found) = live(doc, table, id)? {
                    dead.push((table, id, found.anchor));
                    out.push(found);
                }
            }
            Ok(out)
        };
        let pops = found(SavedTable::PopGroup, &some_ids(col, keys::POP_GROUPS, csrc))?.len();
        found(SavedTable::PopJob, &some_ids(col, keys::POP_JOBS, csrc))?;
        let mut slots = Vec::new();
        let mut zones = Vec::new();
        for district in found(SavedTable::District, &some_ids(col, keys::DISTRICTS, csrc))? {
            slots.extend(some_ids(&district.node, keys::ZONE_SLOTS, district.src));
            zones.extend(some_ids(&district.node, keys::ZONES, district.src));
        }
        for slot in found(SavedTable::ZoneSlot, &slots)? {
            zones.extend(some_id(&slot.node, keys::ZONE, slot.src));
        }
        let mut buildings = Vec::new();
        for zone in found(SavedTable::Zone, &zones)? {
            buildings.extend(some_ids(&zone.node, keys::BUILDINGS, zone.src));
        }
        found(SavedTable::Building, &buildings)?;
        let armies = some_ids(col, keys::ARMY, csrc);
        for army in found(SavedTable::Army, &armies)? {
            countries.extend(some_id(&army.node, keys::OWNER, army.src));
        }
        countries.sort_unstable();
        countries.dedup();

        let mut orphaned = Vec::new();
        for id in [
            some_id(node, keys::BUILD_QUEUE, src),
            some_id(col, keys::ARMY_BUILD_QUEUE, csrc),
        ]
        .into_iter()
        .flatten()
        {
            let Some(queue) = live(doc, SavedTable::ConstructionQueue, id)? else {
                continue;
            };
            if read::scalar_u32(&queue.node, keys::OWNER, queue.src)
                .is_some_and(|o| countries.contains(&o))
            {
                orphaned.push((id, queue.anchor));
            }
        }

        // `orbital_defence` names the planet's orbital ring, or the system's own starbase when
        // that orbits the planet; only a ring goes with the colony.
        let mut ring = None;
        if let Some(fleet) = some_id(node, keys::ORBITAL_DEFENCE, src)
            && let Some(entity) = live(doc, SavedTable::Fleet, fleet)?
            && let Some(station) =
                station_of(doc, &some_ids(&entity.node, keys::SHIPS, entity.src))?
            && station.level.starts_with(ORBITAL_RING_LEVEL)
        {
            let starbase = StarbaseTeardown::of(doc, station, Some(fleet))?;
            ring = Some((starbase.starbase, fleet));
            dead.extend(starbase.dead);
        }
        Ok(Self {
            carrier,
            colony,
            countries,
            dead,
            orphaned,
            pops,
            armies,
            ring,
        })
    }

    /// The planet it stands on; `None` for one aboard a ship.
    pub(crate) fn planet(&self) -> Option<u32> {
        match self.carrier {
            Carrier::Planet { planet, .. } => Some(planet),
            Carrier::Ship => None,
        }
    }

    /// The pops, armies and ring that go, for the description.
    pub(crate) fn what(&self, edit: Message) -> Message {
        let mut parts = Vec::new();
        if self.pops > 0 {
            parts.push(Message::new("counts.pop_group").count(self.pops));
        }
        if !self.armies.is_empty() {
            parts.push(Message::new("counts.army").count(self.armies.len()));
        }
        if self.ring.is_some() {
            parts.push(Message::new("counts.orbital_ring").count(1));
        }
        with_parts(edit, parts)
    }

    /// Write the removal but for the system's lists, the planet's own keys with it.
    fn write(
        &self,
        plan: &mut Plan,
        s: &Session,
        saved: &mut Saved,
        going: &[u32],
    ) -> Result<(), OpError> {
        let doc = &s.doc;
        self.write_dependents(plan, s, saved, going)?;
        let Carrier::Planet { planet, system } = self.carrier else {
            return Ok(());
        };
        let anchor = planet_statement(doc, planet)?.ok_or(OpError::UnknownPlanet(planet))?;
        saved.keep(doc, SavedTable::Planet, planet, anchor)?;
        let edit = plan.edit_planet(doc, planet, system)?;
        let entity = edit.entity()?;
        let spans: Vec<Span> = [
            keys::COLONY,
            keys::OWNER,
            keys::CONTROLLER,
            keys::COLONIZE_DATE,
            keys::ORBITAL_DEFENCE,
        ]
        .into_iter()
        .flat_map(|key| {
            entity
                .find_all(key, &edit.buf)
                .map(Node::span)
                .collect::<Vec<_>>()
        })
        .collect();
        for span in spans {
            edit.bytes().remove_statement(span);
        }
        Ok(())
    }

    /// The tombstones, the orphaned queues and the lists of each of the countries, and a new
    /// capital for an owner that loses its own: one that is not in `going`, every colony the
    /// edit removes.
    pub(crate) fn write_dependents(
        &self,
        plan: &mut Plan,
        s: &Session,
        saved: &mut Saved,
        going: &[u32],
    ) -> Result<(), OpError> {
        let doc = &s.doc;
        tombstone_all(plan, doc, saved, &self.dead)?;
        for &(id, anchor) in &self.orphaned {
            saved.keep(doc, SavedTable::ConstructionQueue, id, anchor)?;
            plan.edit_record(doc, anchor)?
                .set_scalar(&[keys::OWNER], NULL_ID.to_string())?;
        }
        for &country in &self.countries {
            let edit = country_edit(plan, doc, saved, country)?;
            if some_id(edit.entity()?, keys::CAPITAL, &edit.buf) == Some(self.colony) {
                move_capital(doc, edit, going)?;
            }
            unlist(edit, keys::OWNED_PLANETS, &[self.colony], Emptied::Keep)?;
            unlist(
                edit,
                keys::CONTROLLED_COLONIES,
                &[self.colony],
                Emptied::Keep,
            )?;
            if let Carrier::Planet { planet, .. } = self.carrier {
                unlist(edit, keys::CONTROLLED_PLANETS, &[planet], Emptied::Keep)?;
            }
            unlist(edit, keys::OWNED_ARMIES, &self.armies, Emptied::Keep)?;
            if let Some((_, fleet)) = self.ring {
                unlist_fleet(edit, fleet)?;
            }
        }
        Ok(())
    }
}

/// Give a country the colony with the most pops of those it keeps as its capital, as the game
/// does, when the one it has is one of `going`, which its `owned_planets` still lists. One left
/// with no colony names no capital, as no country without colonies does.
pub(crate) fn move_capital(doc: &Document, edit: &mut Edit, going: &[u32]) -> Result<(), OpError> {
    let entity = edit.entity()?;
    let Some(line) = entity.find(keys::CAPITAL, &edit.buf).map(Node::span) else {
        return Ok(());
    };
    if !some_id(entity, keys::CAPITAL, &edit.buf).is_some_and(|capital| going.contains(&capital)) {
        return Ok(());
    }
    let owned = some_ids(entity, keys::OWNED_PLANETS, &edit.buf);
    let mut kept: Option<(u32, u32)> = None;
    for id in owned.into_iter().filter(|id| !going.contains(id)) {
        let pops = live(doc, SavedTable::Colony, id)?
            .and_then(|colony| read::scalar_u32(&colony.node, keys::NUM_SAPIENT_POPS, colony.src))
            .unwrap_or(0);
        if kept.is_none_or(|(_, most)| pops > most) {
            kept = Some((id, pops));
        }
    }
    match kept {
        Some((kept, _)) => edit.set_scalar(&[keys::CAPITAL], kept.to_string())?,
        None => edit.bytes().remove_statement(line),
    }
    Ok(())
}

/// Write the removal of `colonies`, whose planets stay, and take them, their orbital rings and
/// `fleets`, which go too with the ships and colonies `aboard` them, out of their systems' lists:
/// each list once, so that one left with none goes as the game writes it.
pub(crate) fn remove_colonies(
    plan: &mut Plan,
    s: &Session,
    saved: &mut Saved,
    colonies: &[Teardown],
    fleets: &[u32],
    (ships, aboard): (&[u32], &[u32]),
) -> Result<(), OpError> {
    let doc = &s.doc;
    let mut standing: BTreeMap<u32, Vec<&Teardown>> = BTreeMap::new();
    for colony in colonies {
        if let Carrier::Planet { system, .. } = colony.carrier {
            standing.entry(system).or_default().push(colony);
        }
    }
    for (system, colonies) in standing {
        let anchor = system_statement(doc, system).ok_or(OpError::UnknownSystem(system))?;
        saved.keep(doc, SavedTable::System, system, anchor)?;
        let edit = plan.edit(doc, system)?;
        let ids: Vec<u32> = colonies.iter().map(|t| t.colony).collect();
        unlist(edit, keys::COLONIES, &ids, Emptied::Drop)?;
        let rings: Vec<u32> = colonies.iter().filter_map(|t| Some(t.ring?.0)).collect();
        unlist(edit, keys::STARBASES, &rings, Emptied::Null)?;
    }
    let rings = colonies.iter().filter_map(|t| Some(t.ring?.1));
    let fleets: Vec<u32> = rings.chain(fleets.iter().copied()).collect();
    let mut gone = ships_of(colonies.iter().flat_map(|t| &t.dead));
    gone.extend(ships);
    leave_systems(plan, s, saved, &fleets, (&gone, aboard), None)?;
    let going: Vec<u32> = colonies.iter().map(|t| t.colony).collect();
    for colony in colonies {
        colony.write(plan, s, saved, &going)?;
    }
    Ok(())
}

/// A starbase taken down whole: its entry, its station's fleet and ships, and its
/// construction queues with the items they list.
pub(crate) struct StarbaseTeardown {
    pub(crate) starbase: u32,
    /// Its `type`, such as `sarkship_capital`; empty when it has none.
    pub(crate) kind: String,
    pub(crate) fleet: Option<u32>,
    pub(crate) dead: Vec<(SavedTable, u32, Anchor)>,
}

impl StarbaseTeardown {
    /// Starbase `id`, its fleet found through its station's ship; `None` for one the save
    /// does not hold.
    pub(crate) fn read(doc: &Document, id: u32) -> Result<Option<Self>, OpError> {
        let Some(found) = live(doc, SavedTable::Starbase, id)? else {
            return Ok(None);
        };
        let station = Station::read(id, found.anchor, &found.node, found.src);
        let fleet = match some_id(&found.node, keys::STATION, found.src) {
            Some(ship) => live(doc, SavedTable::Ship, ship)?
                .and_then(|ship| some_id(&ship.node, keys::FLEET, ship.src)),
            None => None,
        };
        Self::of(doc, station, fleet).map(Some)
    }

    /// The starbase whose station is a ship of fleet `fleet`, wherever the starbase is listed;
    /// `None` when no starbase's station is in it.
    pub(crate) fn of_fleet(doc: &Document, fleet: u32) -> Result<Option<Self>, OpError> {
        let Some(found) = live(doc, SavedTable::Fleet, fleet)? else {
            return Ok(None);
        };
        let ships = some_ids(&found.node, keys::SHIPS, found.src);
        match station_of(doc, &ships)? {
            Some(station) => Self::of(doc, station, Some(fleet)).map(Some),
            None => Ok(None),
        }
    }

    fn of(doc: &Document, station: Station, fleet: Option<u32>) -> Result<Self, OpError> {
        let mut dead = vec![(SavedTable::Starbase, station.id, station.anchor)];
        if let Some(fleet) = fleet {
            dead.extend(fleet_records(doc, fleet)?);
        }
        for id in station.queues {
            dead.extend(queue_records(doc, id)?);
        }
        Ok(Self {
            starbase: station.id,
            kind: station.kind,
            fleet,
            dead,
        })
    }
}

/// A starbase: its id, statement, level, type and construction queues.
struct Station {
    id: u32,
    anchor: Anchor,
    level: String,
    kind: String,
    queues: Vec<u32>,
}

impl Station {
    fn read(id: u32, anchor: Anchor, node: &Node, src: &[u8]) -> Self {
        Self {
            id,
            anchor,
            level: read::text(node, keys::LEVEL, src),
            kind: read::text(node, keys::TYPE, src),
            queues: starbase_queues(node, src),
        }
    }
}

/// The construction queues of the starbase `node`.
pub(crate) fn starbase_queues(node: &Node, src: &[u8]) -> Vec<u32> {
    [keys::BUILD_QUEUE, keys::SHIPYARD_BUILD_QUEUE]
        .into_iter()
        .filter_map(|key| some_id(node, key, src))
        .collect()
}

/// The starbase whose station is one of `ships`.
fn station_of(doc: &Document, ships: &[u32]) -> Result<Option<Station>, OpError> {
    let lines = IdLines::new(keys::STATION, ships);
    let starbases = rows_where(doc, Table::Entity(EntityKind::Starbase), |bytes| {
        lines.found_in(bytes)
    })?;
    Ok(starbases
        .iter()
        .find(|row| {
            some_id(&row.node, keys::STATION, row.src).is_some_and(|ship| ships.contains(&ship))
        })
        .map(|row| Station::read(row.id, row.anchor, &row.node, row.src)))
}

/// Take fleet `fleet` out of the country's `fleets_manager.owned_fleets` and
/// `sensor_range_fleets`.
pub(crate) fn unlist_fleet(edit: &mut Edit, fleet: u32) -> Result<(), OpError> {
    unlist(edit, keys::SENSOR_RANGE_FLEETS, &[fleet], Emptied::Keep)?;
    let Some(list) = edit
        .entity()?
        .find(keys::FLEETS_MANAGER, &edit.buf)
        .and_then(|manager| manager.find(keys::OWNED_FLEETS, &edit.buf))
    else {
        return Ok(());
    };
    let entries: Vec<Span> = list
        .children()
        .iter()
        .filter(|entry| {
            entry.key.is_none() && read::scalar_u32(entry, keys::FLEET, &edit.buf) == Some(fleet)
        })
        .map(Node::span)
        .collect();
    for span in entries {
        edit.bytes().remove_lines(span);
    }
    Ok(())
}

/// Put `fleets`, and those of them in `sensed`, last in the country's
/// `fleets_manager.owned_fleets` and `sensor_range_fleets`, writing a list it lacks.
pub(crate) fn list_fleets(edit: &mut Edit, fleets: &[u32], sensed: &[u32]) -> Result<(), OpError> {
    append(edit, &place::country::SENSOR_RANGE_FLEETS, sensed)?;
    if fleets.is_empty() {
        return Ok(());
    }
    let entries = |indent: &[u8]| {
        let mut w = Lines::new(indent);
        for fleet in fleets {
            w.line(0, "{");
            w.pair(1, keys::FLEET, &fleet.to_string());
            w.close(0);
            w.separator();
        }
        w.into_bytes()
    };
    let list = edit
        .entity()?
        .find(keys::FLEETS_MANAGER, &edit.buf)
        .and_then(|manager| manager.find(keys::OWNED_FLEETS, &edit.buf))
        .cloned();
    if let Some(list) = list {
        edit.require_block_shape(&list)?;
        let (at, indent) = edit.before_close(&list);
        edit.insert(at, entries(&indent));
        return Ok(());
    }
    let path = [keys::FLEETS_MANAGER];
    insert_key(edit, &path, &place::country::OWNED_FLEETS, |indent| {
        let mut w = Lines::new(indent);
        w.open(0, keys::OWNED_FLEETS);
        w.line(1, "");
        w.bytes(&entries(w.indent(1).as_bytes()));
        w.close(0);
        inline(indent, &w.into_bytes())
    })
}
