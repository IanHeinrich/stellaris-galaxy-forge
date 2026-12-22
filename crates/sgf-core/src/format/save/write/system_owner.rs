//! `SetSystemOwner`: a save system handed from the empire holding its first starbase to
//! another, taken from it, or given to an empire that builds an outpost there. The system's
//! owner is read through that starbase's fleet, so the fleets carry the ownership, and what the
//! empire holds on the system's bodies goes with them. The game reassigns the sector and the
//! megastructures from there.

use std::collections::BTreeMap;

use crate::format::save::read_spec::bodies as listed;
use crate::format::save::write::delete_fleet::{FleetDeletion, counts, remove};
use crate::format::save::write::fleets::stationed;
use crate::format::save::write::id_list::{Emptied, append, held, missing, unlist};
use crate::format::save::write::leaders::{Leave, unassign};
use crate::format::save::write::outpost;
use crate::format::save::write::place::{country as at, insert_key};
use crate::format::save::write::restore::{
    Saved, country_edit, entry, item_index, live, locate, queue_index,
};
use crate::format::save::write::system_kept::CAPITAL;
use crate::format::save::write::teardown::{
    list_fleets, some_id, some_ids, starbase_queues, unlist_fleet,
};
use crate::format::save::{entity, planet_entity, planet_statement, system_statement};
use crate::keys;
use crate::message::{Message, MessageList};
use crate::ops::rules::{named, named_country, with_parts};
use crate::ops::{Edit, OpError, Plan, Planned, SavedTable, Subject};
use crate::overlay::Anchor;
use crate::session::Session;

pub(crate) fn plan_set(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    country: Option<u32>,
) -> Result<Planned, OpError> {
    let node = s
        .graph
        .systems
        .get(&system)
        .ok_or(OpError::UnknownSystem(system))?;
    if let Some(country) = country
        && live(&s.doc, SavedTable::Country, country)?.is_none()
    {
        return Err(OpError::UnknownCountry(country));
    }
    match (s.graph.owners.system(node.first_starbase, None), country) {
        (None, None) => Err(OpError::unchanged(
            Message::new("errors.unchanged.system_unowned").arg("system", named(&s.graph, system)),
        )),
        (Some(from), Some(to)) if from == to => Err(OpError::unchanged(
            Message::new("errors.unchanged.system_owner")
                .arg("system", named(&s.graph, system))
                .arg("empire", named_country(&s.graph, from)),
        )),
        (Some(from), Some(to)) => plan_hand_over(plan, s, system, from, to),
        (Some(from), None) => plan_take(plan, s, system, from),
        (None, Some(to)) => plan_give(plan, s, system, to),
    }
}

/// Give system `system`, which no empire owns, to `to` with an outpost of its own.
fn plan_give(plan: &mut Plan, s: &Session, system: u32, to: u32) -> Result<Planned, OpError> {
    let mut saved = Saved::default();
    outpost::build(plan, s, &mut saved, system, to)?;
    let description = Message::new("ops.gave_system")
        .arg("system", named(&s.graph, system))
        .arg("to", named_country(&s.graph, to));
    Ok(Planned {
        inverse: saved.undoing(&description),
        description,
    })
}

/// Take system `system` from `from`, whose starbases and stations there go.
fn plan_take(plan: &mut Plan, s: &Session, system: u32, from: u32) -> Result<Planned, OpError> {
    let doc = &s.doc;
    let kept = |reason: &'static str| OpError::SystemOwnerKept {
        system,
        reason: Message::new(reason),
    };
    let holdings = Holdings::read(s, system, from)?;
    if !holdings.colonies.is_empty() {
        return Err(kept("errors.reason.has_colony"));
    }
    let going = FleetDeletion::read(s, &holdings.fleets)?;
    if going.carries_capital(doc)? {
        return Err(kept(CAPITAL));
    }
    let mut saved = Saved::default();
    let freed = going.write(plan, s, &mut saved)?;
    for planet in holdings.planets() {
        if freed.contains(&planet) {
            continue;
        }
        let anchor = planet_statement(doc, planet)?.ok_or(OpError::UnknownPlanet(planet))?;
        saved.keep(doc, SavedTable::Planet, planet, anchor)?;
        remove(plan.edit_planet(doc, planet, system)?, keys::CONTROLLER)?;
        let edit = country_edit(plan, doc, &mut saved, from)?;
        unlist(edit, keys::CONTROLLED_PLANETS, &[planet], Emptied::Keep)?;
    }
    plan.stale(Subject::System(system));

    let starbases = going.starbase_count();
    let mut parts = counts([
        (starbases, "counts.starbase"),
        (holdings.fleets.len() - starbases, "counts.station"),
    ]);
    parts.extend(going.aboard());
    let description = Message::new("ops.took_system")
        .arg("system", named(&s.graph, system))
        .arg("from", named_country(&s.graph, from))
        .arg("what", MessageList::and(parts));
    Ok(Planned {
        inverse: saved.undoing(&description),
        description,
    })
}

/// Hand system `system` from `from` to `country` with what `from` holds there.
fn plan_hand_over(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    from: u32,
    country: u32,
) -> Result<Planned, OpError> {
    let holdings = Holdings::read(s, system, from)?;
    let mut saved = Saved::default();
    holdings.leave(plan, s, &mut saved)?;
    holdings.write_places(plan, s, &mut saved, system, country)?;
    holdings.arrive(plan, s, &mut saved, country)?;
    let leave = Leave {
        posting: true,
        council: false,
    };
    unassign(plan, s, &mut saved, &holdings.leaders, leave)?;
    plan.stale(Subject::System(system));

    let handed = Message::new("ops.handed_system")
        .arg("system", named(&s.graph, system))
        .arg("from", named_country(&s.graph, from))
        .arg("to", named_country(&s.graph, country));
    let colonies = match holdings.colonies.len() {
        0 => Vec::new(),
        n => vec![Message::new("counts.colony").count(n)],
    };
    let description = with_parts(handed, colonies);
    Ok(Planned {
        inverse: saved.undoing(&description),
        description,
    })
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
        let Some(index) = queue_index(doc) else {
            return Ok(());
        };
        let items = item_index(doc);
        for &(id, occupier) in queues {
            let Some(anchor) = entry(&index, keys::QUEUES, id) else {
                continue;
            };
            let (node, src) = entity(doc, Subject::Record(anchor), anchor)?;
            let owner = some_id(&node, keys::OWNER, src);
            if !owner.is_some_and(|o| o == self.owner || Some(o) == occupier) {
                continue;
            }
            let mut paid = Vec::new();
            for item in some_ids(&node, keys::ITEMS, src) {
                let Some(anchor) = items.as_ref().and_then(|i| entry(i, keys::ITEMS, item)) else {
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

    fn planets(&self) -> Vec<u32> {
        self.bodies.iter().map(|body| body.planet).collect()
    }

    /// Take the holdings out of the lists of the owner and of any empire occupying a colony.
    fn leave(&self, plan: &mut Plan, s: &Session, saved: &mut Saved) -> Result<(), OpError> {
        let edit = country_edit(plan, &s.doc, saved, self.owner)?;
        self.move_capital(edit)?;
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

    /// Give the owner the first colony it keeps as its capital, when the one it has goes. One
    /// left with no colony names no capital, as no country without colonies does.
    fn move_capital(&self, edit: &mut Edit) -> Result<(), OpError> {
        let capital = edit.entity()?.find(keys::CAPITAL, &edit.buf);
        let Some(line) = capital.map(|node| node.span()) else {
            return Ok(());
        };
        if !some_id(edit.entity()?, keys::CAPITAL, &edit.buf)
            .is_some_and(|capital| self.colonies.contains(&capital))
        {
            return Ok(());
        }
        let owned = held(edit, keys::OWNED_PLANETS)?;
        match owned.into_iter().find(|id| !self.colonies.contains(id)) {
            Some(kept) => edit.set_scalar(&[keys::CAPITAL], kept.to_string())?,
            None => edit.bytes().remove_statement(line),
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
        let seen = match live(doc, SavedTable::Country, self.owner)? {
            Some(owner) => some_ids(&owner.node, keys::SENSOR_RANGE_FLEETS, owner.src),
            None => Vec::new(),
        };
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
