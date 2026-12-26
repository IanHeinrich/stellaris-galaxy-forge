//! `RemoveColony` and `DeleteBody`.
//!
//! A deleted body is left as the game's `remove_planet` leaves one: `<id>=none` in its slot and no
//! `planet=` line in its system. Deposits, survey lists, fleets in orbit and orphaned construction
//! queues are the game's to tidy, which it does at load or lets stand. A dig site on a deleted body
//! goes as `RemoveDigSite` takes one: its entry alone. The body leaves each country's
//! `events.anomalies` as `RemoveAnomaly` takes one out, a special project under way there moves to
//! its empire's capital planet and a patrol there starts its next step. A body added since the file
//! was opened goes as if never added, its slots given back. One that goes with a body, a ring or a
//! system the file held takes what names it along, because a later add can take its id.
//!
//! A colony goes as the game's `destroy_colony` takes it: the planet loses its owner, controller,
//! colonisation date and orbital defence; the colony, its pops, jobs, districts, zones, buildings,
//! defence armies and orbital ring become tombstones and leave the lists of the owner, of an
//! occupier and of the armies' owners; and their queues at the planet are left with no owner. A
//! country whose capital it was gets the colony with the most pops of those it keeps, and so does
//! its sector. Its governor and its armies' commanders lose their posting. A species'
//! home planet and construction items naming the colony are left for the game. A colonised body is
//! never deleted with its colony standing: the game crashes on load when a colony's planet is gone.

use crate::cst::Node;
use crate::emit::system::MOON_FLAG;
use crate::entity::views::EntityKind;
use crate::format::save::dig_sites::{self, DigSite};
use crate::format::save::read::bodies::frame_bodies;
use crate::format::save::read::holders::Holders;
use crate::format::save::read::megastructures::{check_megastructures, check_planet};
use crate::format::save::read::planet_entry::{
    PlanetEntry, colony_kept, is_star, named_planet, named_planet_as, planet_kept, role,
    star_refused,
};
use crate::format::save::ring_world;
use crate::format::save::write::bodies::planet_entry::and_its_moons;
use crate::format::save::write::bodies::{add_body, anomaly};
use crate::format::save::write::empires::holdings::CountryHoldings;
use crate::format::save::write::empires::{sectors, special_projects};
use crate::format::save::write::flags::drop_flags;
use crate::format::save::write::fleets::fleet_teardown::ships_of;
use crate::format::save::write::fleets::orders;
use crate::format::save::write::fleets::presence::Presence;
use crate::format::save::write::fleets::standing_fleets::fleet_owners;
use crate::format::save::write::forget;
use crate::format::save::write::id_list::{unlist, unlist_planets};
use crate::format::save::write::lists;
use crate::format::save::write::megastructures::add_habitat::{HABITAT, HAS_HABITAT, is_habitat};
use crate::format::save::write::table_rows::{Gone, country_edit, tombstone_planets};
use crate::format::save::write::teardown::{Stationed, Teardown, fleet_records, remove_colonies};
use crate::format::save::{entity_at, planet_entity, planet_statement};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::BodyWord;
use crate::ops::{Edit, OpError, Plan, StarEdit, Subject};
use crate::overlay::Anchor;
use crate::projections::geometry::{Body, descendants};
use crate::projections::read;
use crate::session::Session;
use crate::validate::links::Table;

/// The colony on a save planet or moon, as the game's `destroy_colony` leaves it, while the planet
/// stays: the planet loses `colony`, `owner`, `controller`, `colonize_date` and `orbital_defence`.
/// The colony, its pop groups, jobs, districts, zones and buildings, its defence armies and its
/// orbital ring's starbase, ships, fleet, queues and the construction items in those queues become
/// tombstones. A system's own starbase that `orbital_defence` names stays. The colony leaves its
/// system's `colonies`, and the owner's colony, planet, army and fleet lists lose what went, as do
/// an occupier's and the armies' owners'. Their queues at the planet are left with no owner, as the
/// game leaves them, and the items in them stay. A species' `home_planet` is left for the game.
pub(crate) fn plan_remove_colony(
    plan: &mut Plan,
    s: &Session,
    planet: u32,
) -> Result<Message, OpError> {
    let PlanetEntry { node, src, system } = PlanetEntry::open(s, planet)?;
    let teardown = Teardown::read(s, planet, system, &node, src)?;
    check_planet(s, planet, |reason| colony_kept(s, planet, reason))?;
    let colonies = std::slice::from_ref(&teardown);
    remove_colonies(plan, s, colonies, Presence::default())?;
    let named = named_planet(s, planet)?;
    let description = teardown.what(
        Message::new("ops.removed_colony")
            .arg("colony", teardown.colony.to_string())
            .arg("planet", &named),
    );
    Ok(description)
}

/// A save planet and its moons, or a moon alone, as the game's `remove_planet` leaves it: each
/// body's entry becomes `<id>=none` and its `planet=` line leaves the system. A moon deleted alone
/// leaves its parent's `moons`. A colonised body first loses its colony as `RemoveColony` takes it,
/// and a mining or research station goes with the body it works: its fleet and ships become
/// tombstones and leave the system's `fleet_presence` and the controller's `owned_fleets` and
/// `controlled_planets`. An uncolonised body a country controls with no station leaves its
/// `controlled_planets`. Deposits, survey lists, event targets, fleets in orbit and orphaned
/// construction queues are left for the game. A dig site on a deleted body goes as `RemoveDigSite`
/// takes it, and the body leaves each country's `events.anomalies` as `RemoveAnomaly` takes it out.
/// A habitat's host loses its `habitat<id>` flag, and the system its `has_habitat` flag once no
/// habitat is left in it.
pub(crate) fn plan_delete(plan: &mut Plan, s: &Session, planet: u32) -> Result<Message, OpError> {
    if let Some(slot) = s.doc.added().get(EntityKind::Planet, planet) {
        return plan_delete_added(plan, s, planet, slot);
    }
    let PlanetEntry { node, src, system } = PlanetEntry::open(s, planet)?;
    let bodies = frame_bodies(s, system)?;
    let moon = is_moon(&node, src);
    let moons = descendants(&bodies, planet);
    let deleted: Vec<u32> = std::iter::once(planet)
        .chain(moons.iter().copied())
        .collect();
    let deletion = Deletion::read(s, system, &bodies, deleted, Scope::Body, &[])?;
    deletion.write(plan, s, &[])?;
    let added = forget::added_among(s, &deletion.bodies);
    forget::orbits(plan, s, system, &added, &deletion.gone_fleets())?;

    let label = if moon {
        BodyWord::Moon
    } else {
        BodyWord::Planet
    };
    let named = and_its_moons(named_planet_as(&s.doc, label, planet)?.into(), moons.len());
    let deleted = Message::new("ops.deleted").arg("what", named);
    let deleted = match deletion.teardowns.len() {
        0 => deleted,
        1 if deletion.bodies.len() == 1 => Message::new("ops.with_its_colony").arg("edit", deleted),
        1 => Message::new("ops.with_a_colony").arg("edit", deleted),
        n => Message::new("ops.with")
            .arg("edit", deleted)
            .arg("what", Message::new("counts.colony").count(n)),
    };
    Ok(dug(deleted, deletion.sites.len()))
}

/// What a deletion of bodies is part of.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scope {
    /// A body and its moons. A segment refuses the deletion: it goes only with its whole ring.
    Body,
    /// A whole ring world. An uncolonised segment a starbase orbits goes too: a fallen
    /// empire's deep-space citadels orbit its home ring, and the ring's deletion points them
    /// at the star.
    Ring,
    /// A whole system, its stars and every body a starbase orbits with it.
    System,
}

/// Bodies of one system the file held, deleted together as [`plan_delete`] deletes a body
/// and its moons, with what goes first.
pub(crate) struct Deletion {
    system: u32,
    /// The system's bodies before the deletion.
    frame: Vec<Body>,
    pub(crate) bodies: Vec<u32>,
    pub(crate) teardowns: Vec<Teardown>,
    stations: Vec<Stationed>,
    /// Uncolonised bodies with no station that a country controls, as a fallen empire
    /// controls its home ring's segments: each country and body.
    controlled: Vec<(u32, u32)>,
    pub(crate) sites: Vec<(Anchor, DigSite)>,
}

impl Deletion {
    /// `bodies` of `system`, whose bodies are `frame`, refused for a star unless `scope` is
    /// the system, a megastructure row other than those in `going` on or around one, an
    /// uncolonised body a starbase orbits and a segment when `scope` is a body, and any
    /// colony the teardown refuses.
    pub(crate) fn read(
        s: &Session,
        system: u32,
        frame: &[Body],
        bodies: Vec<u32>,
        scope: Scope,
        going: &[u32],
    ) -> Result<Self, OpError> {
        let mut teardowns = Vec::new();
        let mut stations = Vec::new();
        let mut controlled = Vec::new();
        let sites = sites_on(s, &bodies)?;
        for &id in &bodies {
            let (node, src) = planet_entity(&s.doc, id)?;
            let refuse = |reason: Message| planet_kept(s, id, reason);
            let primary = frame.first().is_some_and(|primary| primary.id == id);
            if scope != Scope::System
                && is_star(role(&s.doc, &node, src, primary, s.star_classes()))
            {
                return Err(star_refused(&node, src, id, StarEdit::Delete));
            }
            let held = Holders::of(&s.doc, &node, src);
            let colonised = held.colony.is_some();
            if colonised {
                teardowns.push(match scope {
                    Scope::System => Teardown::read_whole(s, id, system, &node, src)?,
                    Scope::Body | Scope::Ring => Teardown::read(s, id, system, &node, src)?,
                });
            } else if scope == Scope::Body && held.defence.is_some() {
                return Err(refuse(Message::new("errors.reason.starbase_orbits")));
            }
            if scope == Scope::Body {
                check_segment(&node, src, SEGMENT_GOES_WHOLE, refuse)?;
            }
            check_megastructures(&s.doc, id, going, refuse)?;
            if let Some(fleet) = held.station {
                stations.push(Stationed {
                    planet: id,
                    fleet,
                    controller: held.controller,
                    owner: None,
                    dead: fleet_records(&s.doc, fleet)?,
                });
            } else if let Some(country) = held.controller
                && !colonised
            {
                controlled.push((country, id));
            }
        }
        let fleets: Vec<u32> = stations.iter().map(|station| station.fleet).collect();
        let owners = fleet_owners(s, &fleets)?;
        for station in &mut stations {
            station.owner = owners.get(&station.fleet).copied();
        }
        Ok(Self {
            system,
            frame: frame.to_vec(),
            bodies,
            teardowns,
            stations,
            controlled,
            sites,
        })
    }

    /// Write the deletion: the colonies, the stations, the controllers' `controlled_planets`,
    /// the dig sites, the finders' anomaly lists, the system's lists, a surviving parent's
    /// `moons` and habitat flag, the system's `system_flags` and its `has_habitat` once no
    /// habitat is left, and each body's tombstone.
    pub(crate) fn write(
        &self,
        plan: &mut Plan,
        s: &Session,
        system_flags: &[&str],
    ) -> Result<(), OpError> {
        let doc = &s.doc;
        self.write_dependents(plan, s)?;
        // A site goes as `RemoveDigSite` takes it, the entry alone: the game drops an
        // excavating fleet's order on its first day.
        for (anchor, _) in &self.sites {
            plan.erase(doc, Subject::Record(*anchor), *anchor)?;
        }
        anomaly::forget(plan, doc, &self.bodies)?;
        let gone = Gone {
            planets: &self.bodies,
            ..Gone::default()
        };
        forget::deleted(plan, s, self.system, gone)?;
        self.unlist_from_system(plan.edit(doc, self.system)?)?;
        let gone = Presence {
            fleets: self.gone_fleets(),
            ships: ships_of(self.dead()),
            colonies: Vec::new(),
        };
        gone.leave(plan.edit(doc, self.system)?)?;
        gone.go(plan, s, Some(self.system))?;
        orders::next_step(plan, s, self.system, &self.bodies, &gone.fleets)?;
        sectors::lose(plan, s, &self.colonies(), None)?;
        self.write_parents(plan, s)?;
        let last_habitat = self.last_habitat(s)?;
        drop_flags(plan.edit(doc, self.system)?, |flag| {
            system_flags.contains(&flag) || (last_habitat && flag == HAS_HABITAT)
        })?;
        tombstone_planets(plan, doc, self.system, &self.bodies)
    }

    /// Write the colonies, the stations, the controllers' `controlled_planets` and the projects
    /// under way at the bodies.
    pub(crate) fn write_dependents(&self, plan: &mut Plan, s: &Session) -> Result<(), OpError> {
        let doc = &s.doc;
        let going = self.colonies();
        for teardown in &self.teardowns {
            teardown.write_dependents(plan, s, &going)?;
        }
        for station in &self.stations {
            station.write(plan, s)?;
        }
        for &(country, body) in &self.controlled {
            CountryHoldings::planets(&[body]).leave(country_edit(plan, doc, country)?)?;
        }
        special_projects::go_home(plan, doc, &self.bodies, &going)
    }

    /// Take the deleted bodies, their colonies and their orbital rings' starbases out of the
    /// system's lists.
    fn unlist_from_system(&self, edit: &mut Edit) -> Result<(), OpError> {
        unlist_planets(edit, &self.bodies)?;
        unlist(edit, &lists::system::COLONIES, &self.colonies())?;
        unlist(edit, &lists::system::STARBASES, &self.ring_starbases())?;
        Ok(())
    }

    /// The colonies that go.
    pub(crate) fn colonies(&self) -> Vec<u32> {
        self.teardowns.iter().map(|t| t.colony).collect()
    }

    /// The starbases of the orbital rings that go.
    pub(crate) fn ring_starbases(&self) -> Vec<u32> {
        self.teardowns
            .iter()
            .filter_map(|t| t.ring.map(|(starbase, _)| starbase))
            .collect()
    }

    /// The rows the colonies and stations make tombstones.
    pub(crate) fn dead(&self) -> impl Iterator<Item = &(Table, u32, Anchor)> {
        self.teardowns
            .iter()
            .flat_map(|t| &t.dead)
            .chain(self.stations.iter().flat_map(|station| &station.dead))
    }

    /// How many stations go.
    pub(crate) fn station_count(&self) -> usize {
        self.stations.len()
    }

    /// The fleets that go: the orbital rings' and the stations'.
    pub(crate) fn gone_fleets(&self) -> Vec<u32> {
        self.teardowns
            .iter()
            .filter_map(|t| t.ring.map(|(_, fleet)| fleet))
            .chain(self.stations.iter().map(|station| station.fleet))
            .collect()
    }

    /// Take each deleted body out of the `moons` of a parent that stays, with the parent's
    /// `habitat<id>` flag for it.
    fn write_parents(&self, plan: &mut Plan, s: &Session) -> Result<(), OpError> {
        let doc = &s.doc;
        let mut parents: Vec<u32> = self
            .frame
            .iter()
            .filter(|body| self.bodies.contains(&body.id))
            .filter_map(|body| body.parent)
            .filter(|parent| !self.bodies.contains(parent))
            .collect();
        parents.sort_unstable();
        parents.dedup();
        for parent in parents {
            let Some(anchor) = planet_statement(doc, parent)? else {
                continue;
            };
            if !entity_at(doc, anchor).is_ok_and(|found| found.is_some()) {
                continue;
            }
            let children: Vec<u32> = self
                .frame
                .iter()
                .filter(|body| body.parent == Some(parent) && self.bodies.contains(&body.id))
                .map(|body| body.id)
                .collect();
            let flags: Vec<String> = children.iter().map(|id| format!("{HABITAT}{id}")).collect();
            let edit = plan.edit_planet(doc, parent, self.system)?;
            unlist(edit, &lists::planet::MOONS, &children)?;
            drop_flags(edit, |flag| flags.iter().any(|f| f == flag))?;
        }
        Ok(())
    }

    /// Whether a habitat goes and none of the system's other bodies is one.
    fn last_habitat(&self, s: &Session) -> Result<bool, OpError> {
        let mut going = false;
        for body in &self.frame {
            let (node, src) = planet_entity(&s.doc, body.id)?;
            match (is_habitat(&node, src), self.bodies.contains(&body.id)) {
                (true, true) => going = true,
                (true, false) => return Ok(false),
                _ => {}
            }
        }
        Ok(going)
    }
}

/// A body added since the file was opened goes as [`add_body::take_out`] takes it, its
/// slots given back.
fn plan_delete_added(
    plan: &mut Plan,
    s: &Session,
    planet: u32,
    slot: Anchor,
) -> Result<Message, OpError> {
    let (node, src) = planet_entity(&s.doc, planet)?;
    let moon = is_moon(&node, src);
    let sites = add_body::take_out(plan, s, planet, slot)?;

    let label = if moon {
        BodyWord::Moon
    } else {
        BodyWord::Planet
    };
    let named = named_planet_as(&s.doc, label, planet)?;
    let deleted = Message::new("ops.deleted").arg("what", named);
    Ok(dug(deleted, sites))
}

fn is_moon(node: &Node, src: &[u8]) -> bool {
    read::scalar_u32(node, keys::BINARY_FLAGS, src).is_some_and(|f| f & MOON_FLAG != 0)
}

/// The dig sites on any of `planets`.
fn sites_on(s: &Session, planets: &[u32]) -> Result<Vec<(Anchor, DigSite)>, OpError> {
    Ok(dig_sites::sites(&s.doc)?
        .into_iter()
        .filter(|(_, site)| site.planet.is_some_and(|p| planets.contains(&p)))
        .collect())
}

/// `edit`, "and a dig site" when it took `sites` dig sites.
pub(crate) fn dug(edit: Message, sites: usize) -> Message {
    match sites {
        0 => edit,
        n => Message::new("ops.and_dig_sites").arg("edit", edit).count(n),
    }
}

/// Why a ring world segment is not deleted alone.
pub(crate) const SEGMENT_GOES_WHOLE: &str = "errors.reason.segment_goes_whole";

/// Refuse a ring world segment, for the reason the message keyed `reason` gives.
pub(crate) fn check_segment(
    node: &Node,
    src: &[u8],
    reason: &'static str,
    refuse: impl Fn(Message) -> OpError,
) -> Result<(), OpError> {
    if ring_world::is_segment(&read::text(node, keys::PLANET_CLASS, src)) {
        return Err(refuse(Message::new(reason)));
    }
    Ok(())
}
