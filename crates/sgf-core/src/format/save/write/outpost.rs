//! An outpost written into a system no empire owns: its starbase, station ship, fleet and
//! construction queue as new rows, and every list naming them, as a construction ship building
//! one leaves them.

use std::collections::HashSet;

use crate::cst::Node;
use crate::document::Document;
use crate::emit::outpost::{Condition, OUTPOST_LEVEL, Outpost, Section};
use crate::entity::views::EntityKind;
use crate::format::save::added::Table;
use crate::format::save::alloc::SlotTable;
use crate::format::save::read_spec::bodies;
use crate::format::save::write::flags::today;
use crate::format::save::write::id_list::{Emptied, append, append_in, items, missing, unlist};
use crate::format::save::write::place::{country as at, insert_key, planet, system as within};
use crate::format::save::write::restore::{Saved, country_edit, live};
use crate::format::save::write::shared::write_slot;
use crate::format::save::write::teardown::{list_fleets, some_id};
use crate::format::save::{
    entity_at, fleet_kind_block, planet_entity, planet_statement, system_statement,
    writes_randomized, writes_required_components,
};
use crate::keys;
use crate::ops::rules::{named, named_country};
use crate::ops::{Edit, Emitted, OpError, Plan, SavedTable, Subject};
use crate::overlay::Anchor;
use crate::projections::name::NameTemplate;
use crate::projections::read;
use crate::session::Session;

/// The `ship_size` of the design an empire builds its outposts from.
const OUTPOST_SIZE: &str = "starbase_outpost";
/// The hull of an outpost no technology or design adds to.
const HITPOINTS: &str = "5000";
/// How far from the star an outpost stands along each axis: this, and this much more for each
/// step of the star's `planet_size`.
const DISTANCE: (f64, f64) = (11.7, 0.33);

/// Build an outpost of `country` in system `system`, first in the system's `starbases`, which
/// makes the system its own.
pub(crate) fn build(
    plan: &mut Plan,
    s: &Session,
    saved: &mut Saved,
    system: u32,
    country: u32,
) -> Result<(), OpError> {
    let doc = &s.doc;
    let design = Design::of(doc, country)?.ok_or_else(|| OpError::NoOutpostDesign {
        empire: named_country(&s.graph, country),
        system: named(&s.graph, system),
    })?;
    let star = Star::of(doc, system)?;
    let condition = condition(s, country)?;
    let mut starbases = SlotTable::of(doc, EntityKind::Starbase)?;
    let mut ships = SlotTable::of(doc, EntityKind::Ship)?;
    let mut fleets = SlotTable::of(doc, EntityKind::Fleet)?;
    let mut queues = SlotTable::of(doc, Table::ConstructionQueue)?;
    let slots = [
        starbases.append(),
        ships.append(),
        fleets.append(),
        queues.append(),
    ];
    let [starbase, ship, fleet, queue] = slots.map(|slot| slot.id());
    let outpost = Outpost {
        starbase,
        ship,
        fleet,
        queue,
        owner: country,
        design: design.id,
        culture: design.culture.as_deref(),
        sections: &design.sections,
        required_components: writes_required_components(doc).then_some(design.required),
        system,
        star: star.id,
        star_name: &star.name,
        at: star.outpost_at(),
        condition: &condition,
        built: &today(doc)?.to_string(),
        randomized: writes_randomized(doc),
        properties: fleet_kind_block(doc),
    };
    let row = Emitted::Record;
    write_slot(plan, doc, slots[0], &mut starbases, row, |indent| {
        outpost.starbase_row(indent)
    })?;
    write_slot(plan, doc, slots[1], &mut ships, row, |indent| {
        outpost.ship_row(indent)
    })?;
    write_slot(plan, doc, slots[2], &mut fleets, row, |indent| {
        outpost.fleet_row(indent)
    })?;
    write_slot(plan, doc, slots[3], &mut queues, row, |indent| {
        outpost.queue_row(indent)
    })?;
    saved.absent(SavedTable::Starbase, starbase);
    saved.absent(SavedTable::Ship, ship);
    saved.absent(SavedTable::Fleet, fleet);
    saved.absent(SavedTable::ConstructionQueue, queue);

    let anchor = system_statement(doc, system).ok_or(OpError::UnknownSystem(system))?;
    saved.keep(doc, SavedTable::System, system, anchor)?;
    let edit = plan.edit(doc, system)?;
    append(edit, &within::FLEET_PRESENCE, &[fleet])?;
    put_first(edit, starbase)?;

    let foreign = star.controller.filter(|&other| other != country);
    // A station at the star keeps it its own country's.
    let controls = foreign.is_none() || !star.stationed;
    if let Some(other) = foreign.filter(|_| controls)
        && live(doc, SavedTable::Country, other)?.is_some()
    {
        let edit = country_edit(plan, doc, saved, other)?;
        unlist(edit, keys::CONTROLLED_PLANETS, &[star.id], Emptied::Keep)?;
    }
    let anchor = planet_statement(doc, star.id)?.ok_or(OpError::UnknownPlanet(star.id))?;
    saved.keep(doc, SavedTable::Planet, star.id, anchor)?;
    let edit = plan.edit_planet(doc, star.id, system)?;
    let controller = controls.then_some((&planet::CONTROLLER, country));
    for (place, id) in controller
        .into_iter()
        .chain([(&planet::ORBITAL_DEFENCE, fleet)])
    {
        match edit.entity()?.find(place.key, &edit.buf).is_some() {
            true => edit.set_scalar(&[place.key], id.to_string())?,
            false => insert_key(edit, &[], place, |_| format!("{}={id}", place.key))?,
        }
    }

    let edit = country_edit(plan, doc, saved, country)?;
    list_fleets(edit, &[fleet], &[fleet])?;
    if !controls {
        return Ok(());
    }
    let new = missing(edit, keys::CONTROLLED_PLANETS, &[star.id])?;
    append(edit, &at::CONTROLLED_PLANETS, &new)
}

/// Put `starbase` first in the system's `starbases`, over the null id that says no empire owns
/// the system.
fn put_first(edit: &mut Edit, starbase: u32) -> Result<(), OpError> {
    let list = edit
        .entity()?
        .find(keys::STARBASES, &edit.buf)
        .cloned()
        .ok_or_else(|| edit.parse_error(0, format!("missing {}", keys::STARBASES)))?;
    match items(edit, &list).first() {
        Some(&(crate::NULL_ID, span)) => edit.replace_span(span, starbase.to_string()),
        Some(&(_, span)) => edit.insert(span.start, format!("{starbase} ").into_bytes()),
        None => append_in(edit, &list, keys::STARBASES, &[starbase])?,
    }
    Ok(())
}

/// The star an outpost orbits: the first body its system lists.
struct Star {
    id: u32,
    name: NameTemplate,
    at: (f64, f64),
    size: u32,
    controller: Option<u32>,
    /// Whether a mining or research station orbits it.
    stationed: bool,
}

impl Star {
    fn of(doc: &Document, system: u32) -> Result<Self, OpError> {
        let missing =
            |reason: &str| Subject::System(system).parse_error(0, format!("the system {reason}"));
        let id = *bodies(doc, system)?
            .first()
            .ok_or_else(|| missing("lists no bodies"))?;
        let (node, src) = planet_entity(doc, id)?;
        let subject = Subject::Planet { id, system };
        let start = node.span().start;
        Ok(Self {
            id,
            name: read::name(&node, src),
            at: read::coordinate(&node, src).map_err(|e| subject.parse_error(start, e))?,
            size: read::required(&node, keys::PLANET_SIZE, src)
                .map_err(|e| subject.parse_error(start, e))?,
            controller: some_id(&node, keys::CONTROLLER, src),
            stationed: some_id(&node, keys::SHIPCLASS_ORBITAL_STATION, src).is_some(),
        })
    }

    fn outpost_at(&self) -> (f64, f64) {
        let away = DISTANCE.0 + DISTANCE.1 * f64::from(self.size);
        (self.at.0 + away, self.at.1 - away)
    }
}

/// The design an empire builds its outposts from, as its station writes it. A station the game
/// built names a copy of its own, which the game also makes on load for one naming this.
struct Design {
    id: u32,
    culture: Option<String>,
    sections: Vec<Section>,
    /// How many `required_component` lines it has.
    required: usize,
}

impl Design {
    /// The one of `country`'s designs that is an outpost's.
    fn of(doc: &Document, country: u32) -> Result<Option<Self>, OpError> {
        let country =
            live(doc, SavedTable::Country, country)?.ok_or(OpError::UnknownCountry(country))?;
        let designs = country
            .node
            .find(keys::SHIP_DESIGN_COLLECTION, country.src)
            .map(|collection| read::ids(collection, keys::SHIP_DESIGN, country.src))
            .unwrap_or_default();
        for id in designs {
            let Some(row) = doc.index().entity(keys::SHIP_DESIGN, u64::from(id)) else {
                continue;
            };
            let anchor = Anchor::Original(row.stmt);
            let found = entity_at(doc, anchor)
                .map_err(|e| Subject::Record(anchor).parse_error(e.offset, e.reason))?;
            if let Some((node, src)) = found
                && let Some(design) = Self::read(id, &node, src)
            {
                return Ok(Some(design));
            }
        }
        Ok(None)
    }

    fn read(id: u32, node: &Node, src: &[u8]) -> Option<Self> {
        let stage = node.find(keys::GROWTH_STAGES, src)?.children().first()?;
        if read::scalar(stage, keys::SHIP_SIZE, src)? != OUTPOST_SIZE {
            return None;
        }
        Some(Self {
            id,
            culture: owned_text(node, keys::GRAPHICAL_CULTURE, src),
            sections: stage
                .find_all(keys::SECTION, src)
                .filter_map(|section| read_section(section, src))
                .collect(),
            required: stage.find_all(keys::REQUIRED_COMPONENT, src).count(),
        })
    }
}

/// The section of a design, with its components a ship writes as weapons: those in no utility
/// or hangar slot.
fn read_section(section: &Node, src: &[u8]) -> Option<Section> {
    let armed = |slot: &str| !slot.contains("UTILITY") && !slot.contains("STRIKE_CRAFT");
    Some(Section {
        template: owned_text(section, keys::TEMPLATE, src)?,
        slot: owned_text(section, keys::SLOT, src)?,
        weapons: section
            .find_all(keys::COMPONENT, src)
            .filter_map(|component| {
                let slot = owned_text(component, keys::SLOT, src).filter(|slot| armed(slot))?;
                Some((owned_text(component, keys::TEMPLATE, src)?, slot))
            })
            .collect(),
    })
}

fn owned_text(node: &Node, key: &str, src: &[u8]) -> Option<String> {
    read::scalar(node, key, src).map(str::to_owned)
}

/// The station of the lowest-numbered outpost of `country` with nothing damaged, and its fleet
/// when the station stands alone in it, or a bare hull for an empire with no outpost.
fn condition(s: &Session, country: u32) -> Result<Condition, OpError> {
    let doc = &s.doc;
    let owned: HashSet<u32> = s
        .graph
        .owners
        .fleets
        .get(&country)
        .into_iter()
        .flatten()
        .copied()
        .collect();
    let mut stations: Vec<(u32, u32, u32)> = s
        .graph
        .owners
        .stations
        .iter()
        .filter_map(|(&starbase, station)| Some((starbase, station.ship, station.fleet?)))
        .filter(|(_, _, fleet)| owned.contains(fleet))
        .collect();
    stations.sort_unstable();
    for (starbase, ship, fleet) in stations {
        let Some(starbase) = live(doc, SavedTable::Starbase, starbase)? else {
            continue;
        };
        if read::scalar(&starbase.node, keys::LEVEL, starbase.src) != Some(OUTPOST_LEVEL) {
            continue;
        }
        let Some(ship) = live(doc, SavedTable::Ship, ship)? else {
            continue;
        };
        let written = |key: &str| owned_text(&ship.node, key, ship.src);
        let whole = |max: &str, now: &str| written(max).or_else(|| written(now));
        let Some(hitpoints) = whole(keys::MAX_HITPOINTS, keys::HITPOINTS) else {
            continue;
        };
        let power = live(doc, SavedTable::Fleet, fleet)?
            .filter(|fleet| read::ids(&fleet.node, keys::SHIPS, fleet.src).len() == 1)
            .and_then(|fleet| {
                let written = |key: &str| owned_text(&fleet.node, key, fleet.src);
                Some((
                    written(keys::MILITARY_POWER)?,
                    written(keys::DIPLOMACY_WEIGHT)?,
                ))
            });
        return Ok(Condition {
            hitpoints,
            shield: whole(keys::MAX_SHIELD_HITPOINTS, keys::SHIELD_HITPOINTS),
            armor: whole(keys::MAX_ARMOR_HITPOINTS, keys::ARMOR_HITPOINTS),
            power,
        });
    }
    Ok(Condition {
        hitpoints: HITPOINTS.to_owned(),
        shield: None,
        armor: None,
        power: None,
    })
}
