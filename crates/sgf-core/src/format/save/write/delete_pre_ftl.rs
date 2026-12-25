//! `DeletePreFtl`: a pre-FTL country taken out with its colonies and its fleets, its homeworld
//! left as it was or as the tomb world the game's `nuke_pre_ftls_effect` makes. A colony goes as
//! [`super::remove_planet`] takes one, a fleet as [`super::delete_fleet`] does and the country
//! as [`super::delete_system`] does. Other countries' observation posts stay.

use crate::NULL_ID;
use crate::document::Document;
use crate::entity::views::EntityKind;
use crate::format::save::added::{Table, rows_where};
use crate::format::save::write::delete_fleet::FleetDeletion;
use crate::format::save::write::deposits;
use crate::format::save::write::flags::{add_flags, today};
use crate::format::save::write::place;
use crate::format::save::write::planet_class::write_own_look;
use crate::format::save::write::planet_entry::PlanetEntry;
use crate::format::save::write::pre_ftl::{drop_dependents, tombstone_country};
use crate::format::save::write::remove_planet::check_planet;
use crate::format::save::write::restore::{IdLines, Saved, live};
use crate::format::save::write::system_kept::PRIMITIVE;
use crate::format::save::write::teardown::{Teardown, remove_colonies, some_id, some_ids};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{Form, check_text, named_country};
use crate::ops::{OpError, Plan, Planned, PreFtlRemains, SavedTable, TombWorld};
use crate::projections::read;
use crate::session::Session;

/// Each colony it owns goes as `RemoveColony` takes one, each fleet it owns, such as the station it
/// has in orbit in the early space age, as `DeleteFleet` takes one, but that its system gets no
/// `previous_owner`, and then the country as `DeleteSystem` takes a pre-FTL one: the country, its
/// leaders and situations and the spy networks on it or of it become tombstones, and the other
/// countries' relations with it go. The planet stays, its `original_owner` naming the dead country
/// as the game leaves it. A `PreFtlRemains::TombWorld` also gives the homeworld its class, with
/// that class's own model and landscape, its deposits, last in the planet's list, and those of its
/// flags the planet lacks, dated the save's date; the planet's other deposits and its features
/// stay, where the game rolls new ones. Another country's observation post over the planet stays.
pub(crate) fn plan_delete(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    leave: &PreFtlRemains,
) -> Result<Planned, OpError> {
    let doc = &s.doc;
    let found = live(doc, SavedTable::Country, country)?.ok_or(OpError::UnknownCountry(country))?;
    if read::text(&found.node, keys::TYPE, found.src) != PRIMITIVE {
        return Err(OpError::NotPreFtl(country));
    }
    let owned = some_ids(&found.node, keys::OWNED_PLANETS, found.src);
    let capital = some_id(&found.node, keys::CAPITAL, found.src);
    let colonies = colony_planets(doc, &owned)?;
    let homeworld = colonies
        .iter()
        .find(|&&(colony, _)| Some(colony) == capital)
        .or(colonies.first())
        .map(|&(_, planet)| planet);

    let mut teardowns = Vec::new();
    for &(_, planet) in &colonies {
        let PlanetEntry { node, src, system } = PlanetEntry::open(s, planet)?;
        let teardown = Teardown::read(s, planet, system, &node, src)?;
        let refuse = |reason: Message| OpError::ColonyKept {
            body: planet,
            reason,
        };
        check_planet(s, planet, refuse)?;
        teardowns.push(teardown);
    }
    let rings: Vec<u32> = teardowns.iter().filter_map(|t| Some(t.ring?.1)).collect();
    let mut fleets = read::owned_fleets(&found.node, found.src);
    fleets.retain(|fleet| *fleet != NULL_ID && !rings.contains(fleet));
    let armies: Vec<u32> = teardowns.iter().flat_map(|t| t.armies.clone()).collect();
    let gone = FleetDeletion::read(s, fleets, &armies)?;

    let mut saved = Saved::default();
    let aboard = (gone.with.ships.as_slice(), &*gone.with.colonies());
    remove_colonies(plan, s, &mut saved, &teardowns, &gone.fleets, aboard)?;
    gone.write_beside(plan, s, &mut saved, Some(country))?;
    let ruined = match (leave, homeworld) {
        (PreFtlRemains::TombWorld(world), Some(planet)) => Some((world, planet)),
        _ => None,
    };
    let added = match ruined {
        Some((world, planet)) => ruin(plan, s, planet, world)?,
        None => Vec::new(),
    };
    drop_dependents(plan, s, &mut saved, country, &gone.with)?;
    tombstone_country(plan, doc, &mut saved, country)?;

    let named = named_country(&s.graph, country);
    let description = match ruined {
        Some((world, _)) if world.class.is_some() => Message::new("ops.removed_pre_ftl.tomb_world"),
        _ => Message::new("ops.removed_pre_ftl.planet"),
    }
    .arg("empire", named.clone());
    let restored = Message::new("ops.restored").arg("what", named);
    Ok(Planned {
        inverse: deposits::with_removals(&added, vec![saved.inverse(restored.clone())], restored),
        description,
    })
}

/// The planet the capital of country `country` stands on, `None` when it has none.
pub(crate) fn capital_planet(doc: &Document, country: u32) -> Result<Option<u32>, OpError> {
    let found = live(doc, SavedTable::Country, country)?.ok_or(OpError::UnknownCountry(country))?;
    let capital = some_id(&found.node, keys::CAPITAL, found.src);
    let planets = colony_planets(doc, capital.as_slice())?;
    Ok(planets.first().map(|&(_, planet)| planet))
}

/// Each of `colonies` a planet holds, with that planet.
fn colony_planets(doc: &Document, colonies: &[u32]) -> Result<Vec<(u32, u32)>, OpError> {
    if colonies.is_empty() {
        return Ok(Vec::new());
    }
    let lines = IdLines::new(keys::COLONY, colonies);
    let planets = rows_where(doc, Table::Entity(EntityKind::Planet), |bytes| {
        lines.found_in(bytes)
    })?;
    Ok(planets
        .iter()
        .filter_map(|planet| {
            let colony = some_id(&planet.node, keys::COLONY, planet.src)?;
            colonies.contains(&colony).then_some((colony, planet.id))
        })
        .collect())
}

/// Leave planet `planet`, whose colony goes, as `world` says, returning the deposits it gains.
fn ruin(plan: &mut Plan, s: &Session, planet: u32, world: &TombWorld) -> Result<Vec<u32>, OpError> {
    let PlanetEntry { node, src, system } = PlanetEntry::open(s, planet)?;
    let date = today(&s.doc)?.hours().to_string();
    let edit = plan.edit_planet(&s.doc, planet, system)?;
    if let Some(to) = &world.class {
        check_text("errors.what.planet_class", &to.class, Form::Bare)?;
        if to.class != read::text(&node, keys::PLANET_CLASS, src) {
            write_own_look(edit, &node, src, to)?;
        }
    }
    let held = node.find(keys::FLAGS, src);
    let mut fresh: Vec<(&str, String)> = Vec::new();
    for flag in &world.flags {
        check_text("errors.what.flag", flag, Form::Bare)?;
        let on = held.is_some_and(|held| held.find(flag, src).is_some());
        if !on && !fresh.iter().any(|(name, _)| name == flag) {
            fresh.push((flag, date.clone()));
        }
    }
    add_flags(edit, &fresh, &place::planet::FLAGS)?;
    deposits::add_all(plan, &s.doc, planet, &world.deposits)
}
