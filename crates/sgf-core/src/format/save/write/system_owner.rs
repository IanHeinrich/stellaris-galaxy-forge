//! `SetSystemOwner`: a save system handed from the empire holding its first starbase to
//! another, taken from it, or given to an empire that builds an outpost there. The system's
//! owner is read through that starbase's fleet, so the fleets carry the ownership, and what the
//! empire holds on the system's bodies goes with them. The game reassigns the sector and the
//! megastructures from there.

use std::collections::{BTreeMap, BTreeSet};

use crate::document::Document;
use crate::format::save::galaxy::fleets::position;
use crate::format::save::read_spec::bodies as listed;
use crate::format::save::write::delete_fleet::{FleetDeletion, counts, remove};
use crate::format::save::write::fleets::stationed;
use crate::format::save::write::id_list::{Emptied, append, held, missing, unlist};
use crate::format::save::write::leaders::{Leave, unassign};
use crate::format::save::write::outpost::{Star, Yard};
use crate::format::save::write::place::{country as at, insert_key};
use crate::format::save::write::restore::{Saved, country_edit, is_live, live, locate};
use crate::format::save::write::system_kept::CAPITAL;
use crate::format::save::write::teardown::{
    list_fleets, move_capital, some_id, some_ids, starbase_queues, unlist_fleet,
};
use crate::format::save::{entity, planet_entity, planet_statement, system_statement};
use crate::keys;
use crate::message::{Message, MessageList};
use crate::ops::rules::{named, named_country, systems, with_parts};
use crate::ops::{Edit, Op, OpError, Plan, Planned, SavedTable, Subject};
use crate::overlay::Anchor;
use crate::session::Session;

/// To hand it over, the owner gives `country` what it holds there: the starbases' and orbital
/// stations' fleets, out of its `owned_fleets` and `sensor_range_fleets` and into `country`'s, the
/// last only for a fleet it listed there itself; its colonies, by the planet's `owner` and
/// `controller`, both countries' `owned_planets`, `controlled_colonies` and `controlled_planets`,
/// and the garrison armies; the uncolonised bodies it controls; and the construction queues it owns
/// at any of them, with the `paying_country` of the items it queued there. The governors of those
/// colonies and the leaders of those armies stay with it, posted nowhere, and keep a council seat.
/// When its capital is handed over, the first colony left in its `owned_planets` takes the
/// capital's place; with none left it loses its `capital`, and the game removes it within a day. A
/// `country` without a `capital` gets the first colony it is handed as one. A colony another empire
/// occupies goes to `country` too, leaves the occupier's lists and has its queues enabled, while
/// the occupying armies are left to the game, which removes them on load. The game brings the
/// sectors, the megastructures and the countries' `owned_megastructures` into line itself, so they
/// are not written. Mobile fleets and what any other country holds in the system stay as they are,
/// and so do military stations that are no starbase's, such as a marauder clan's void dwellings:
/// fleets of `shipclass_military_station` that stay with their country.
///
/// To leave it to no empire, the op takes what the owner holds there: its starbases and orbital
/// stations go as `DeleteFleet` takes them, which leaves the null id in the system's first place
/// for a starbase and the owner in its `previous_owner`, and every body it still controls loses its
/// `controller`. The sector and the megastructures are the game's to bring into line.
///
/// To give `country` a system no empire owns, the op builds it an outpost to its own outpost
/// design: a starbase, first in the system's `starbases`, with its station ship and fleet beside
/// the star, the first body the system lists, and its construction queue. The star names the
/// country as its `controller` and the fleet as its `orbital_defence`, and the country lists both.
/// A star where another country has a station keeps that country as its `controller`. The ship
/// takes the full hull, shields and armour of another outpost of the empire, and the game works out
/// their maximums.
pub(crate) fn plan_set(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    country: Option<u32>,
) -> Result<Planned, OpError> {
    let mut yard = Yard::default();
    let change = Change::read(s, &mut yard, system, country)?;
    change.plan(plan, s, &mut yard)
}

/// Plan together the `SetSystemOwner`s that `ops` opens with, as far as each reads nothing
/// another writes, so that they leave the save as one after another would. Returns how many
/// that is, or `None` when the first is refused. Each would otherwise read and write again the
/// megabytes a late save's empires hold. One the rest can't join is planned as [`plan_set`]
/// does, since the plan has read its empires by then.
pub(crate) fn plan_run(
    plan: &mut Plan,
    s: &Session,
    ops: &[Op],
) -> Result<Option<(usize, Planned)>, OpError> {
    let mut run = Run::default();
    let mut yard = Yard::default();
    for op in ops {
        let &Op::SetSystemOwner { system, country } = op else {
            break;
        };
        // One refused is applied alone, which says why.
        let Ok(change) = Change::read(s, &mut yard, system, country) else {
            break;
        };
        let joins = run.admits(plan, s, &change)?;
        if joins || run.changes.is_empty() {
            run.changes.push(change);
        }
        if !joins {
            break;
        }
    }
    let changes = run.changes;
    match changes.as_slice() {
        [] => return Ok(None),
        [change] => return Ok(Some((1, change.plan(plan, s, &mut yard)?))),
        _ => {}
    }

    let mut saved = Saved::default();
    let mut taken: Vec<(u32, &Holdings)> = Vec::new();
    let mut leaders = Vec::new();
    for change in &changes {
        match change {
            Change::Give { system, star, to } => {
                yard.build(plan, s, &mut saved, (*system, star), *to)?;
            }
            Change::Take { system, held } => taken.push((*system, held)),
            Change::HandOver { system, held, to } => {
                held.hand_over(plan, s, &mut saved, *system, *to)?;
                leaders.extend_from_slice(&held.leaders);
                yard.hand(*to, &held.fleets);
            }
        }
    }
    relieve(plan, s, &mut saved, &leaders)?;
    if !taken.is_empty() {
        write_taken(plan, s, &mut saved, &taken)?;
    }
    let description = Message::new("ops.set").arg("what", systems(changes.len()));
    Ok(Some((
        changes.len(),
        Planned {
            inverse: saved.undoing(&description),
            description,
        },
    )))
}

/// A system's change of owner, with what it moves read and nothing written.
enum Change {
    /// `to` builds an outpost at the star of a system no empire owns.
    Give { system: u32, star: Star, to: u32 },
    /// The owner loses the system, and its starbases and stations there go.
    Take { system: u32, held: Holdings },
    /// The owner's holdings go to `to`.
    HandOver {
        system: u32,
        held: Holdings,
        to: u32,
    },
}

impl Change {
    fn read(
        s: &Session,
        yard: &mut Yard,
        system: u32,
        country: Option<u32>,
    ) -> Result<Self, OpError> {
        let node = s
            .graph
            .systems
            .get(&system)
            .ok_or(OpError::UnknownSystem(system))?;
        if let Some(country) = country
            && !is_live(&s.doc, SavedTable::Country, country)?
        {
            return Err(OpError::UnknownCountry(country));
        }
        match (s.graph.owners.system(node.first_starbase, None), country) {
            (None, None) => Err(OpError::unchanged(
                Message::new("errors.unchanged.system_unowned")
                    .arg("system", named(&s.graph, system)),
            )),
            (Some(from), Some(to)) if from == to => Err(OpError::unchanged(
                Message::new("errors.unchanged.system_owner")
                    .arg("system", named(&s.graph, system))
                    .arg("empire", named_country(&s.graph, from)),
            )),
            (Some(from), Some(to)) => Ok(Self::HandOver {
                system,
                held: Holdings::read(s, system, from)?,
                to,
            }),
            (Some(from), None) => {
                let held = Holdings::read(s, system, from)?;
                if !held.colonies.is_empty() {
                    return Err(OpError::SystemHasColony(named(&s.graph, system)));
                }
                Ok(Self::Take { system, held })
            }
            (None, Some(to)) => Ok(Self::Give {
                system,
                star: yard.site(s, system, to)?,
                to,
            }),
        }
    }

    /// Plan the change on its own.
    fn plan(&self, plan: &mut Plan, s: &Session, yard: &mut Yard) -> Result<Planned, OpError> {
        let mut saved = Saved::default();
        let description = match self {
            Self::Give { system, star, to } => {
                yard.build(plan, s, &mut saved, (*system, star), *to)?;
                Message::new("ops.gave_system")
                    .arg("system", named(&s.graph, *system))
                    .arg("to", named_country(&s.graph, *to))
            }
            Self::Take { system, held } => take(plan, s, &mut saved, *system, held)?,
            Self::HandOver { system, held, to } => {
                held.hand_over(plan, s, &mut saved, *system, *to)?;
                relieve(plan, s, &mut saved, &held.leaders)?;
                let handed = Message::new("ops.handed_system")
                    .arg("system", named(&s.graph, *system))
                    .arg("from", named_country(&s.graph, held.owner))
                    .arg("to", named_country(&s.graph, *to));
                let colonies = match held.colonies.len() {
                    0 => Vec::new(),
                    n => vec![Message::new("counts.colony").count(n)],
                };
                with_parts(handed, colonies)
            }
        };
        Ok(Planned {
            inverse: saved.undoing(&description),
            description,
        })
    }

    /// Every entity the change writes but the countries.
    fn writes(&self, doc: &Document) -> Vec<(SavedTable, u32)> {
        match self {
            Self::Give { system, star, .. } => {
                vec![(SavedTable::System, *system), (SavedTable::Planet, star.id)]
            }
            // Each fleet goes from the list of the system it stands in.
            Self::Take { system, held } => {
                let stands = |&fleet: &u32| Some((SavedTable::System, position(doc, fleet)?.0));
                let mut writes = held.writes(*system);
                writes.extend(held.fleets.iter().filter_map(stands));
                writes
            }
            Self::HandOver { system, held, .. } => held.writes(*system),
        }
    }

    /// The countries that lose something, and the one that gains it.
    fn sides(&self) -> (Vec<u32>, Option<u32>) {
        match self {
            Self::Give { star, to, .. } => (star.loser(*to).into_iter().collect(), Some(*to)),
            Self::Take { held, .. } => (vec![held.owner], None),
            Self::HandOver { held, to, .. } => {
                let occupiers = held.occupiers.keys().copied().filter(|o| o != to);
                (occupiers.chain([held.owner]).collect(), Some(*to))
            }
        }
    }
}

/// The changes [`plan_run`] plans together, and what they write.
#[derive(Default)]
struct Run {
    changes: Vec<Change>,
    written: BTreeSet<(SavedTable, u32)>,
    losing: BTreeSet<u32>,
    gaining: BTreeSet<u32>,
}

impl Run {
    /// Whether `change` joins the run. No entity is written twice and no country both loses and
    /// gains, so no change reads what another wrote; and each country's lists take what every
    /// change adds or removes in splices apart from one another.
    fn admits(&mut self, plan: &mut Plan, s: &Session, change: &Change) -> Result<bool, OpError> {
        let doc = &s.doc;
        let writes: BTreeSet<_> = change.writes(doc).into_iter().collect();
        let (losing, gaining) = change.sides();
        if !writes.is_disjoint(&self.written)
            || losing.iter().any(|id| self.gaining.contains(id))
            || gaining.is_some_and(|id| self.losing.contains(&id))
        {
            return Ok(false);
        }
        let joins = match change {
            Change::Give { .. } => true,
            Change::Take { held, .. } => !held.carries(doc)?,
            Change::HandOver { held, .. } => {
                !held.takes_capital(plan.edit_country(doc, held.owner)?)?
            }
        };
        if !joins {
            return Ok(false);
        }
        if let Some(id) = gaining
            && !takes_more(plan.edit_country(doc, id)?)?
        {
            return Ok(false);
        }
        self.written.extend(writes);
        self.losing.extend(losing);
        self.gaining.extend(gaining);
        Ok(true)
    }
}

/// Whether the country has a capital and an id in each list a system adds to, so that whatever
/// is added lands after the last one.
fn takes_more(edit: &Edit) -> Result<bool, OpError> {
    for key in [
        keys::SENSOR_RANGE_FLEETS,
        keys::OWNED_ARMIES,
        keys::OWNED_PLANETS,
        keys::CONTROLLED_COLONIES,
        keys::CONTROLLED_PLANETS,
    ] {
        if held(edit, key)?.is_empty() {
            return Ok(false);
        }
    }
    let country = edit.entity()?;
    let fleets = country
        .find(keys::FLEETS_MANAGER, &edit.buf)
        .and_then(|manager| manager.find(keys::OWNED_FLEETS, &edit.buf));
    let owns = fleets.is_some_and(|list| !list.children().is_empty());
    Ok(owns && country.find(keys::CAPITAL, &edit.buf).is_some())
}

/// Take the `leaders` of systems handed over, who stay with their country, off their posts
/// there.
fn relieve(
    plan: &mut Plan,
    s: &Session,
    saved: &mut Saved,
    leaders: &[u32],
) -> Result<(), OpError> {
    let leave = Leave {
        posting: true,
        council: false,
    };
    unassign(plan, s, saved, leaders, leave)
}

/// Take system `system` from its owner, whose `held` starbases and stations there go. Returns
/// the description.
fn take(
    plan: &mut Plan,
    s: &Session,
    saved: &mut Saved,
    system: u32,
    held: &Holdings,
) -> Result<Message, OpError> {
    let going = write_taken(plan, s, saved, &[(system, held)])?;
    let starbases = going.starbase_count();
    let mut parts = counts([
        (starbases, "counts.starbase"),
        (held.fleets.len() - starbases, "counts.station"),
    ]);
    parts.extend(going.aboard());
    Ok(Message::new("ops.took_system")
        .arg("system", named(&s.graph, system))
        .arg("from", named_country(&s.graph, held.owner))
        .arg("what", MessageList::and(parts)))
}

/// Take each of `taken`, a system with what its owner holds there. Returns what went, refused
/// when an empire's capital is aboard.
fn write_taken(
    plan: &mut Plan,
    s: &Session,
    saved: &mut Saved,
    taken: &[(u32, &Holdings)],
) -> Result<FleetDeletion, OpError> {
    let doc = &s.doc;
    let fleets = taken.iter().flat_map(|(_, held)| &held.fleets).copied();
    let going = FleetDeletion::read(s, fleets.collect(), &[])?;
    if going.carries_capital(doc)? {
        let system = taken.first().map_or(crate::NULL_ID, |&(system, _)| system);
        return Err(OpError::SystemOwnerKept {
            system: named(&s.graph, system),
            reason: Message::new(CAPITAL),
        });
    }
    let freed = going.write(plan, s, saved)?;
    for &(system, held) in taken {
        for planet in held.planets() {
            if freed.contains(&planet) {
                continue;
            }
            let anchor = planet_statement(doc, planet)?.ok_or(OpError::UnknownPlanet(planet))?;
            saved.keep(doc, SavedTable::Planet, planet, anchor)?;
            remove(plan.edit_planet(doc, planet, system)?, keys::CONTROLLER)?;
            let edit = country_edit(plan, doc, saved, held.owner)?;
            unlist(edit, keys::CONTROLLED_PLANETS, &[planet], Emptied::Keep)?;
        }
        plan.stale(Subject::System(system));
    }
    Ok(going)
}

/// A body the owner holds: a colony of its own, or an uncolonised body it controls.
struct Held {
    planet: u32,
    colonised: bool,
}

/// What another empire occupies of the system's colonies.
#[derive(Default)]
struct Occupied {
    colonies: Vec<u32>,
    planets: Vec<u32>,
}

/// A construction queue to hand over, `enabled` when an occupation had disabled it.
struct Queue {
    id: u32,
    anchor: Anchor,
    enabled: bool,
    /// The items in it that the owner or the queue's own owner pays for.
    items: Vec<(u32, Anchor)>,
}

/// What `owner` holds in a system, which goes with it.
struct Holdings {
    owner: u32,
    fleets: Vec<u32>,
    bodies: Vec<Held>,
    colonies: Vec<u32>,
    armies: Vec<u32>,
    /// The colonies' governors and the garrisons' commanders.
    leaders: Vec<u32>,
    queues: Vec<Queue>,
    occupiers: BTreeMap<u32, Occupied>,
}

impl Holdings {
    fn read(s: &Session, system: u32, owner: u32) -> Result<Self, OpError> {
        let doc = &s.doc;
        let owned = s.graph.owners.fleets.get(&owner);
        let owns = |fleet: u32| owned.is_some_and(|fleets| fleets.contains(&fleet));
        let mut held = Self {
            owner,
            fleets: Vec::new(),
            bodies: Vec::new(),
            colonies: Vec::new(),
            armies: Vec::new(),
            leaders: Vec::new(),
            queues: Vec::new(),
            occupiers: BTreeMap::new(),
        };
        // Each queue with the empire occupying its colony.
        let mut queues: Vec<(u32, Option<u32>)> = Vec::new();

        let anchor = system_statement(doc, system).ok_or(OpError::UnknownSystem(system))?;
        let (node, src) = entity(doc, Subject::System(system), anchor)?;
        for id in some_ids(&node, keys::STARBASES, src) {
            let station = s.graph.owners.stations.get(&id);
            let Some(fleet) = station.and_then(|s| s.fleet).filter(|&f| owns(f)) else {
                continue;
            };
            held.fleets.push(fleet);
            if let Some(starbase) = live(doc, SavedTable::Starbase, id)? {
                let own = starbase_queues(&starbase.node, starbase.src);
                queues.extend(own.into_iter().map(|queue| (queue, None)));
            }
        }

        for planet in listed(doc, system)? {
            let (node, src) = planet_entity(doc, planet)?;
            let station = some_id(&node, keys::SHIPCLASS_ORBITAL_STATION, src);
            held.fleets
                .extend(station.filter(|&f| owns(f) && stationed(s, f, system)));
            let controller = some_id(&node, keys::CONTROLLER, src);
            let colony = some_id(&node, keys::COLONY, src);
            let mut occupier = None;
            if let Some(colony) = colony {
                if some_id(&node, keys::OWNER, src) != Some(owner) {
                    continue;
                }
                occupier = controller.filter(|&c| c != owner);
                if let Some(occupier) = occupier {
                    let lists = held.occupiers.entry(occupier).or_default();
                    lists.colonies.push(colony);
                    lists.planets.push(planet);
                }
                held.colonies.push(colony);
                queues.extend(held.read_colony(s, colony)?.map(|queue| (queue, occupier)));
            }
            if colony.is_some() || controller == Some(owner) {
                held.bodies.push(Held {
                    planet,
                    colonised: colony.is_some(),
                });
            }
            let queue = some_id(&node, keys::BUILD_QUEUE, src);
            queues.extend(queue.map(|queue| (queue, occupier)));
        }
        held.fleets.sort_unstable();
        held.fleets.dedup();
        held.read_queues(s, &queues)?;
        Ok(held)
    }

    /// The garrison of colony `id` and the leaders posted there, whose army queue it returns.
    fn read_colony(&mut self, s: &Session, id: u32) -> Result<Option<u32>, OpError> {
        let doc = &s.doc;
        let Some(colony) = live(doc, SavedTable::Colony, id)? else {
            return Ok(None);
        };
        for army in some_ids(&colony.node, keys::ARMY, colony.src) {
            if let Some(found) = live(doc, SavedTable::Army, army)?
                && some_id(&found.node, keys::OWNER, found.src) == Some(self.owner)
                && some_id(&found.node, keys::SHIP, found.src).is_none()
            {
                self.armies.push(army);
                self.leaders
                    .extend(some_id(&found.node, keys::LEADER, found.src));
            }
        }
        self.leaders
            .extend(some_id(&colony.node, keys::GOVERNOR, colony.src));
        Ok(some_id(&colony.node, keys::ARMY_BUILD_QUEUE, colony.src))
    }

    /// Those of `queues` the owner owns, or the empire occupying their colony does.
    fn read_queues(&mut self, s: &Session, queues: &[(u32, Option<u32>)]) -> Result<(), OpError> {
        let doc = &s.doc;
        for &(id, occupier) in queues {
            let Some(anchor) = locate(doc, SavedTable::ConstructionQueue, id)? else {
                continue;
            };
            let (node, src) = entity(doc, Subject::Record(anchor), anchor)?;
            let owner = some_id(&node, keys::OWNER, src);
            if !owner.is_some_and(|o| o == self.owner || Some(o) == occupier) {
                continue;
            }
            let mut paid = Vec::new();
            for item in some_ids(&node, keys::ITEMS, src) {
                let Some(anchor) = locate(doc, SavedTable::ConstructionItem, item)? else {
                    continue;
                };
                let (node, src) = entity(doc, Subject::Record(anchor), anchor)?;
                let payer = some_id(&node, keys::PAYING_COUNTRY, src);
                if payer.is_some_and(|p| p == self.owner || Some(p) == owner) {
                    paid.push((item, anchor));
                }
            }
            self.queues.push(Queue {
                id,
                anchor,
                enabled: occupier.is_some(),
                items: paid,
            });
        }
        Ok(())
    }

    /// Every entity the holdings are written in but the countries, with the system itself.
    fn writes(&self, system: u32) -> Vec<(SavedTable, u32)> {
        let mut writes = vec![(SavedTable::System, system)];
        for (table, ids) in [
            (SavedTable::Fleet, &self.fleets),
            (SavedTable::Planet, &self.planets()),
            (SavedTable::Army, &self.armies),
            (SavedTable::Leader, &self.leaders),
        ] {
            writes.extend(ids.iter().map(|&id| (table, id)));
        }
        for queue in &self.queues {
            writes.push((SavedTable::ConstructionQueue, queue.id));
            let items = queue.items.iter();
            writes.extend(items.map(|&(item, _)| (SavedTable::ConstructionItem, item)));
        }
        writes
    }

    /// Whether the owner's capital, which `owner` names, is among the colonies.
    fn takes_capital(&self, owner: &Edit) -> Result<bool, OpError> {
        let capital = some_id(owner.entity()?, keys::CAPITAL, &owner.buf);
        Ok(capital.is_some_and(|capital| self.colonies.contains(&capital)))
    }

    /// Whether a ship of the fleets has a colony, an army or a leader aboard.
    fn carries(&self, doc: &Document) -> Result<bool, OpError> {
        for &fleet in &self.fleets {
            let Some(fleet) = live(doc, SavedTable::Fleet, fleet)? else {
                continue;
            };
            for ship in some_ids(&fleet.node, keys::SHIPS, fleet.src) {
                let Some(ship) = live(doc, SavedTable::Ship, ship)? else {
                    continue;
                };
                let aboard = [keys::COLONY, keys::ARMY, keys::LEADER];
                if aboard
                    .into_iter()
                    .any(|key| some_id(&ship.node, key, ship.src).is_some())
                {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Hand the holdings, in system `system`, to `to`. Their leaders are left on their posts.
    fn hand_over(
        &self,
        plan: &mut Plan,
        s: &Session,
        saved: &mut Saved,
        system: u32,
        to: u32,
    ) -> Result<(), OpError> {
        self.leave(plan, s, saved)?;
        self.write_places(plan, s, saved, system, to)?;
        self.arrive(plan, s, saved, to)?;
        plan.stale(Subject::System(system));
        Ok(())
    }

    fn planets(&self) -> Vec<u32> {
        self.bodies.iter().map(|body| body.planet).collect()
    }

    /// Take the holdings out of the lists of the owner and of any empire occupying a colony.
    fn leave(&self, plan: &mut Plan, s: &Session, saved: &mut Saved) -> Result<(), OpError> {
        let edit = country_edit(plan, &s.doc, saved, self.owner)?;
        move_capital(&s.doc, edit, &self.colonies)?;
        unlist(edit, keys::OWNED_ARMIES, &self.armies, Emptied::Keep)?;
        unlist(edit, keys::OWNED_PLANETS, &self.colonies, Emptied::Keep)?;
        unlist(
            edit,
            keys::CONTROLLED_COLONIES,
            &self.colonies,
            Emptied::Keep,
        )?;
        unlist(
            edit,
            keys::CONTROLLED_PLANETS,
            &self.planets(),
            Emptied::Keep,
        )?;
        for &fleet in &self.fleets {
            unlist_fleet(edit, fleet)?;
        }
        Ok(())
    }

    /// Name `to` on the bodies, the armies, the construction queues and their items.
    fn write_places(
        &self,
        plan: &mut Plan,
        s: &Session,
        saved: &mut Saved,
        system: u32,
        to: u32,
    ) -> Result<(), OpError> {
        let doc = &s.doc;
        for body in &self.bodies {
            let id = body.planet;
            let anchor = planet_statement(doc, id)?.ok_or(OpError::UnknownPlanet(id))?;
            saved.keep(doc, SavedTable::Planet, id, anchor)?;
            let edit = plan.edit_planet(doc, id, system)?;
            if body.colonised {
                edit.set_scalar(&[keys::OWNER], to.to_string())?;
            }
            edit.set_scalar(&[keys::CONTROLLER], to.to_string())?;
        }
        for &id in &self.armies {
            let Some(anchor) = locate(doc, SavedTable::Army, id)? else {
                continue;
            };
            saved.keep(doc, SavedTable::Army, id, anchor)?;
            plan.edit_record(doc, anchor)?
                .set_scalar(&[keys::OWNER], to.to_string())?;
        }
        for queue in &self.queues {
            saved.keep(doc, SavedTable::ConstructionQueue, queue.id, queue.anchor)?;
            let edit = plan.edit_record(doc, queue.anchor)?;
            edit.set_scalar(&[keys::OWNER], to.to_string())?;
            let disabled = edit.entity()?.find(keys::DISABLED, &edit.buf);
            if let Some(disabled) = disabled.map(|node| node.span()).filter(|_| queue.enabled) {
                edit.bytes().remove_statement(disabled);
            }
            for &(item, anchor) in &queue.items {
                saved.keep(doc, SavedTable::ConstructionItem, item, anchor)?;
                plan.edit_record(doc, anchor)?
                    .set_scalar(&[keys::PAYING_COUNTRY], to.to_string())?;
            }
        }
        Ok(())
    }

    /// Put the holdings in the lists of `to`, which already names what it occupied, and give it
    /// a capital when these are its first colonies.
    fn arrive(
        &self,
        plan: &mut Plan,
        s: &Session,
        saved: &mut Saved,
        to: u32,
    ) -> Result<(), OpError> {
        let doc = &s.doc;
        for (&occupier, lists) in self.occupiers.iter().filter(|&(&o, _)| o != to) {
            let edit = country_edit(plan, doc, saved, occupier)?;
            unlist(
                edit,
                keys::CONTROLLED_COLONIES,
                &lists.colonies,
                Emptied::Keep,
            )?;
            unlist(
                edit,
                keys::CONTROLLED_PLANETS,
                &lists.planets,
                Emptied::Keep,
            )?;
        }
        let seen = held(
            country_edit(plan, doc, saved, self.owner)?,
            keys::SENSOR_RANGE_FLEETS,
        )?;
        let edit = country_edit(plan, doc, saved, to)?;
        let sensed: Vec<u32> = self
            .fleets
            .iter()
            .copied()
            .filter(|f| seen.contains(f))
            .collect();
        let sensed = missing(edit, keys::SENSOR_RANGE_FLEETS, &sensed)?;
        list_fleets(edit, &self.fleets, &sensed)?;
        // In file order, since those the country lacks are written one after another.
        for (place, ids) in [
            (&at::OWNED_ARMIES, &self.armies),
            (&at::OWNED_PLANETS, &self.colonies),
            (&at::CONTROLLED_COLONIES, &self.colonies),
            (&at::CONTROLLED_PLANETS, &self.planets()),
        ] {
            let ids = missing(edit, place.key, ids)?;
            append(edit, place, &ids)?;
        }
        if let Some(first) = self.colonies.first()
            && edit.entity()?.find(keys::CAPITAL, &edit.buf).is_none()
        {
            let line = |_: &[u8]| format!("{}={first}", keys::CAPITAL);
            insert_key(edit, &[], &at::CAPITAL, line)?;
        }
        Ok(())
    }
}
