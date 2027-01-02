//! A colony taken down as the game's `destroy_colony` takes it, and a station at a deleted
//! body taken with it.

use std::collections::BTreeMap;

use crate::NULL_ID;
use crate::Span;
use crate::cst::Node;
use crate::document::Document;
use crate::format::save::read::colony::{colony_of, posted};
use crate::format::save::read::colony_loss::{district_records, doomed};
use crate::format::save::read::holders::Holders;
use crate::format::save::read::planet_entry::{colony_kept, refused_on};
use crate::format::save::read::table_rows::{Found, IdLines, live, live_where, some_id, some_ids};
use crate::format::save::write::empires::holdings::{CountryHoldings, move_capital};
use crate::format::save::write::empires::sectors;
use crate::format::save::write::fleets::fleet_teardown::ships_of;
use crate::format::save::write::fleets::presence::Presence;
use crate::format::save::write::id_list::unlist;
use crate::format::save::write::leaders::leave_post::{Leave, leave_places};
use crate::format::save::write::lists;
use crate::format::save::write::table_rows::{country_edit, tombstone_all};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{counted, with_parts};
use crate::ops::{OpError, Plan};
use crate::overlay::Anchor;
use crate::projections::read;
use crate::session::Session;
use crate::validate::links::Table;

/// The level every orbital ring's starbase has, whatever its tier.
pub const ORBITAL_RING_LEVEL: &str = "starbase_level_orbital_ring";

/// Fleet `fleet` and its ships, as tombstones to write.
pub(crate) fn fleet_records(
    doc: &Document,
    fleet: u32,
) -> Result<Vec<(Table, u32, Anchor)>, OpError> {
    let Some(found) = live(doc, Table::Fleet, fleet)? else {
        return Ok(Vec::new());
    };
    let mut records = vec![(Table::Fleet, fleet, found.anchor)];
    for ship in some_ids(&found.node, keys::SHIPS, found.src) {
        if let Some(ship_found) = live(doc, Table::Ship, ship)? {
            records.push((Table::Ship, ship, ship_found.anchor));
        }
    }
    Ok(records)
}

/// Queue `queue` and the construction items it lists, as tombstones to write, so that no
/// item is left in a dead queue.
fn queue_records(doc: &Document, queue: u32) -> Result<Vec<(Table, u32, Anchor)>, OpError> {
    let Some(found) = live(doc, Table::Queue, queue)? else {
        return Ok(Vec::new());
    };
    let mut records = vec![(Table::Queue, queue, found.anchor)];
    for item in some_ids(&found.node, keys::ITEMS, found.src) {
        if let Some(item_found) = live(doc, Table::QueueItem, item)? {
            records.push((Table::QueueItem, item, item_found.anchor));
        }
    }
    Ok(records)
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
    pub(crate) dead: Vec<(Table, u32, Anchor)>,
}

impl Stationed {
    /// Tombstone the fleet and its ships, take the fleet out of its owner's and the
    /// controller's `owned_fleets` and `sensor_range_fleets`, and the body out of the
    /// controller's `controlled_planets`. The system's lists are the caller's.
    pub(crate) fn write(&self, plan: &mut Plan, s: &Session) -> Result<(), OpError> {
        let doc = &s.doc;
        tombstone_all(plan, doc, &self.dead)?;
        let (fleets, planets) = ([self.fleet], [self.planet]);
        let fleet = CountryHoldings::fleets(&fleets);
        if let Some(owner) = self.owner.filter(|&owner| self.controller != Some(owner)) {
            fleet.leave(country_edit(plan, doc, owner)?)?;
        }
        if let Some(country) = self.controller {
            let worked = CountryHoldings {
                planets: &planets,
                ..fleet
            };
            worked.leave(country_edit(plan, doc, country)?)?;
        }
        Ok(())
    }
}

/// The pop groups of colony `colony` that are down to size 0 and out of `listed`, its
/// `pop_groups`. 4.6 keeps such a row, and logs an error at load for one whose colony is gone.
fn emptied_groups(doc: &Document, colony: u32, listed: &[u32]) -> Result<Vec<u32>, OpError> {
    let lines = IdLines::new(keys::PLANET, &[colony]);
    let emptied = |node: &Node, src: &[u8]| {
        some_id(node, keys::PLANET, src) == Some(colony)
            && read::scalar_u32(node, keys::SIZE, src) == Some(0)
    };
    let named = |bytes: &[u8]| lines.found_in(bytes);
    let groups = live_where(doc, Table::PopGroup, named, emptied)?;
    let ids = groups.into_iter().map(|(id, _)| id);
    Ok(ids.filter(|id| !listed.contains(id)).collect())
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
    pub(crate) dead: Vec<(Table, u32, Anchor)>,
    /// The queues at the planet or ship of one of `countries`, left with no owner.
    pub(crate) orphaned: Vec<Anchor>,
    pub(crate) pops: usize,
    pub(crate) armies: Vec<u32>,
    /// Its governor and its armies' commanders, who stay with their empires.
    leaders: Vec<u32>,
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
        let refuse = |reason: Message| colony_kept(s, planet, reason);
        let held = Holders::of(doc, node, src);
        let colony = (held.colony).ok_or_else(|| refused_on(s, "errors.op.no_colony", planet))?;
        if held.owner.is_none() && !whole {
            return Err(refuse(Message::new("errors.reason.no_owner")));
        }
        let entity = live(doc, Table::Colony, colony)?.ok_or_else(|| {
            refuse(Message::new("errors.reason.colony_missing").arg("colony", colony.to_string()))
        })?;
        if !whole {
            for army in some_ids(&entity.node, keys::ARMY, entity.src) {
                let aboard = live(doc, Table::Army, army)?
                    .and_then(|army| some_id(&army.node, keys::SHIP, army.src));
                if aboard.is_some() {
                    return Err(refuse(Message::new("errors.reason.army_aboard")));
                }
            }
        }
        let holders = held.owner.into_iter().chain(held.controller).collect();
        let carrier = Carrier::Planet { planet, system };
        Self::of(s, carrier, (node, src), (colony, &entity), holders)
    }

    /// The colony aboard ship `ship` of a fleet `owner` owns, as every arkship has one; `None`
    /// when the ship has none the save holds.
    pub(crate) fn aboard(
        s: &Session,
        ship: u32,
        owner: Option<u32>,
    ) -> Result<Option<Self>, OpError> {
        let doc = &s.doc;
        let Some(ship) = live(doc, Table::Ship, ship)? else {
            return Ok(None);
        };
        let Some(colony) = colony_of(doc, &ship.node, ship.src) else {
            return Ok(None);
        };
        let Some(entity) = live(doc, Table::Colony, colony)? else {
            return Ok(None);
        };
        let holders = owner.into_iter().collect();
        let on = (&ship.node, ship.src);
        Self::of(s, Carrier::Ship, on, (colony, &entity), holders).map(Some)
    }

    /// What goes with colony `colony`, whose carrier's entity is `node` and which `countries`
    /// hold.
    fn of(
        s: &Session,
        carrier: Carrier,
        (node, src): (&Node, &[u8]),
        (colony, entity): (u32, &Found<'_>),
        mut countries: Vec<u32>,
    ) -> Result<Self, OpError> {
        let doc = &s.doc;
        let (col, csrc) = (&entity.node, entity.src);
        let mut dead = vec![(Table::Colony, colony, entity.anchor)];
        let mut found = |table: Table, ids: &[u32]| doomed(doc, &mut dead, table, ids);
        let listed = some_ids(col, keys::POP_GROUPS, csrc);
        let pops = found(Table::PopGroup, &listed)?.len();
        found(Table::PopGroup, &emptied_groups(doc, colony, &listed)?)?;
        found(Table::PopJob, &some_ids(col, keys::POP_JOBS, csrc))?;
        let armies = some_ids(col, keys::ARMY, csrc);
        for army in found(Table::Army, &armies)? {
            countries.extend(some_id(&army.node, keys::OWNER, army.src));
        }
        dead.extend(district_records(
            doc,
            &some_ids(col, keys::DISTRICTS, csrc),
        )?);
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
            let Some(queue) = live(doc, Table::Queue, id)? else {
                continue;
            };
            if read::scalar_u32(&queue.node, keys::OWNER, queue.src)
                .is_some_and(|o| countries.contains(&o))
            {
                orphaned.push(queue.anchor);
            }
        }

        // `orbital_defence` names the planet's orbital ring, or the system's own starbase when
        // that orbits the planet; only a ring goes with the colony.
        let mut ring = None;
        if let Some(fleet) = some_id(node, keys::ORBITAL_DEFENCE, src)
            && let Some(starbase) = StarbaseTeardown::of_fleet(s, fleet)?
            && starbase.level.starts_with(ORBITAL_RING_LEVEL)
        {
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
            leaders: posted(doc, entity, &armies)?,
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
        let parts = counted(&[
            (self.pops, "counts.pop_group"),
            (self.armies.len(), "counts.army"),
            (usize::from(self.ring.is_some()), "counts.orbital_ring"),
        ]);
        with_parts(edit, parts)
    }

    /// Write the removal but for the system's lists, the planet's own keys with it.
    fn write(&self, plan: &mut Plan, s: &Session, going: &[u32]) -> Result<(), OpError> {
        let doc = &s.doc;
        self.write_dependents(plan, s, going)?;
        let Carrier::Planet { planet, system } = self.carrier else {
            return Ok(());
        };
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

    /// The tombstones, the orphaned queues, the lists of each of the countries, the leaders posted
    /// there free, as the game leaves them, and a new capital for an owner that loses its own: one
    /// that is not in `going`, every colony the edit removes.
    pub(crate) fn write_dependents(
        &self,
        plan: &mut Plan,
        s: &Session,
        going: &[u32],
    ) -> Result<(), OpError> {
        let doc = &s.doc;
        tombstone_all(plan, doc, &self.dead)?;
        for &anchor in &self.orphaned {
            plan.edit_record(doc, anchor)?
                .set_scalar(&[keys::OWNER], NULL_ID.to_string())?;
        }
        let ring: Vec<u32> = self.ring.iter().map(|&(_, fleet)| fleet).collect();
        let (colonies, planet) = ([self.colony], self.planet());
        let holdings = CountryHoldings {
            colonies: &colonies,
            planets: planet.as_slice(),
            armies: &self.armies,
            fleets: &ring,
        };
        for &country in &self.countries {
            let edit = country_edit(plan, doc, country)?;
            if some_id(edit.entity()?, keys::CAPITAL, &edit.buf) == Some(self.colony) {
                move_capital(doc, edit, going)?;
            }
            holdings.leave(edit)?;
        }
        leave_places(plan, doc, &self.leaders, Leave::POSTING)
    }
}

/// Write the removal of `colonies`, whose planets stay, and take them, their orbital rings and
/// `with`, fleets that go too, out of their systems' lists and their sectors.
pub(crate) fn remove_colonies(
    plan: &mut Plan,
    s: &Session,
    colonies: &[Teardown],
    mut with: Presence,
) -> Result<(), OpError> {
    let doc = &s.doc;
    let mut standing: BTreeMap<u32, Vec<&Teardown>> = BTreeMap::new();
    for colony in colonies {
        if let Carrier::Planet { system, .. } = colony.carrier {
            standing.entry(system).or_default().push(colony);
        }
    }
    for (system, colonies) in standing {
        let edit = plan.edit(doc, system)?;
        let ids: Vec<u32> = colonies.iter().map(|t| t.colony).collect();
        unlist(edit, &lists::system::COLONIES, &ids)?;
        let rings: Vec<u32> = colonies.iter().filter_map(|t| Some(t.ring?.0)).collect();
        unlist(edit, &lists::system::STARBASES, &rings)?;
    }
    with.fleets
        .extend(colonies.iter().filter_map(|t| Some(t.ring?.1)));
    with.ships
        .extend(ships_of(colonies.iter().flat_map(|t| &t.dead)));
    with.go(plan, s, None)?;
    let going: Vec<u32> = colonies.iter().map(|t| t.colony).collect();
    let aboard = with.colonies.iter().chain(&going).copied();
    sectors::lose(plan, s, &aboard.collect::<Vec<u32>>(), None)?;
    for colony in colonies {
        colony.write(plan, s, &going)?;
    }
    Ok(())
}

/// A starbase taken down whole: its entry, its station's fleet and ships, and its
/// construction queues with the items they list.
pub(crate) struct StarbaseTeardown {
    pub(crate) starbase: u32,
    level: String,
    /// Its `type`, such as `sarkship_capital`; empty when it has none.
    pub(crate) kind: String,
    pub(crate) fleet: Option<u32>,
    pub(crate) dead: Vec<(Table, u32, Anchor)>,
}

impl StarbaseTeardown {
    /// Starbase `id`, its fleet found through its station's ship; `None` for one the save
    /// does not hold.
    pub(crate) fn read(doc: &Document, id: u32) -> Result<Option<Self>, OpError> {
        let Some(found) = live(doc, Table::Starbase, id)? else {
            return Ok(None);
        };
        let fleet = match some_id(&found.node, keys::STATION, found.src) {
            Some(ship) => live(doc, Table::Ship, ship)?
                .and_then(|ship| some_id(&ship.node, keys::FLEET, ship.src)),
            None => None,
        };
        Self::of(doc, id, &found, fleet).map(Some)
    }

    /// The starbase whose station is a ship of fleet `fleet`, wherever the starbase is listed;
    /// `None` when no starbase's station is in it.
    pub(crate) fn of_fleet(s: &Session, fleet: u32) -> Result<Option<Self>, OpError> {
        let doc = &s.doc;
        let Some(found) = live(doc, Table::Fleet, fleet)? else {
            return Ok(None);
        };
        let ships = some_ids(&found.node, keys::SHIPS, found.src);
        let Some(id) = s.graph.owners.starbase_of(&ships) else {
            return Ok(None);
        };
        let Some(found) = live(doc, Table::Starbase, id)? else {
            return Ok(None);
        };
        Self::of(doc, id, &found, Some(fleet)).map(Some)
    }

    fn of(doc: &Document, id: u32, found: &Found, fleet: Option<u32>) -> Result<Self, OpError> {
        let (node, src) = (&found.node, found.src);
        let mut dead = vec![(Table::Starbase, id, found.anchor)];
        if let Some(fleet) = fleet {
            dead.extend(fleet_records(doc, fleet)?);
        }
        for queue in starbase_queues(node, src) {
            dead.extend(queue_records(doc, queue)?);
        }
        Ok(Self {
            starbase: id,
            level: read::text(node, keys::LEVEL, src),
            kind: read::text(node, keys::TYPE, src),
            fleet,
            dead,
        })
    }
}

/// The construction queues of the starbase `node`.
pub(crate) fn starbase_queues(node: &Node, src: &[u8]) -> Vec<u32> {
    [keys::BUILD_QUEUE, keys::SHIPYARD_BUILD_QUEUE]
        .into_iter()
        .filter_map(|key| some_id(node, key, src))
        .collect()
}
