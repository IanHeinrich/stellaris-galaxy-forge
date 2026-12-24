//! An outpost written into a system no empire owns: its starbase, station ship, fleet and
//! construction queue as new rows, and every list naming them, as a construction ship building
//! one leaves them.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, HashSet};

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
use crate::format::save::write::restore::{Saved, country_edit, is_live, live};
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
pub const OUTPOST_SIZE: &str = "starbase_outpost";
/// The hull of an outpost no technology or design adds to.
const HITPOINTS: &str = "5000";
/// How far from the star an outpost stands along each axis: this, and this much more for each
/// step of the star's `planet_size`.
const DISTANCE: (f64, f64) = (11.7, 0.33);

/// The outposts of one plan. Each takes the rows past the ones before it, and takes after
/// another outpost of its empire as if those before it stood in the save.
#[derive(Default)]
pub(crate) struct Yard {
    tables: Option<Tables>,
    designs: BTreeMap<u32, Design>,
    /// The condition of each outpost built, by its empire and its starbase.
    built: BTreeMap<(u32, u32), Condition>,
    /// The fleets the plan hands each empire.
    handed: BTreeMap<u32, Vec<u32>>,
}

struct Tables {
    starbases: SlotTable,
    ships: SlotTable,
    fleets: SlotTable,
    queues: SlotTable,
}

impl Tables {
    fn of(doc: &Document) -> Result<Self, OpError> {
        Ok(Self {
            starbases: SlotTable::of(doc, EntityKind::Starbase)?,
            ships: SlotTable::of(doc, EntityKind::Ship)?,
            fleets: SlotTable::of(doc, EntityKind::Fleet)?,
            queues: SlotTable::of(doc, Table::ConstructionQueue)?,
        })
    }
}

impl Yard {
    /// The star an outpost of `country` in system `system` would orbit, refused when the empire
    /// has no design to build one from.
    pub(crate) fn site(&mut self, s: &Session, system: u32, country: u32) -> Result<Star, OpError> {
        if let Entry::Vacant(unread) = self.designs.entry(country) {
            let design = Design::of(&s.doc, country)?.ok_or_else(|| OpError::NoOutpostDesign {
                empire: named_country(&s.graph, country),
                system: named(&s.graph, system),
            })?;
            unread.insert(design);
        }
        Star::of(&s.doc, system)
    }

    /// Count `fleets` among those of `country`, which the plan hands them to.
    pub(crate) fn hand(&mut self, country: u32, fleets: &[u32]) {
        self.handed.entry(country).or_default().extend(fleets);
    }

    /// The condition of a new outpost of `country`: see [`standing`].
    fn condition(&self, s: &Session, country: u32) -> Result<Condition, OpError> {
        let handed = self.handed.get(&country).map_or(&[][..], Vec::as_slice);
        let of_country = (country, 0)..=(country, u32::MAX);
        let built = self.built.range(of_country).next();
        let built = built.map(|(&(_, starbase), condition)| (starbase, condition.clone()));
        let lowest = standing(s, country, handed)?
            .into_iter()
            .chain(built)
            .min_by_key(|&(starbase, _)| starbase);
        Ok(lowest.map_or_else(bare_hull, |(_, condition)| condition))
    }

    /// Build an outpost of `country` at `star`, first in the `starbases` of its system
    /// `system`, which makes the system its own. [`Self::site`] gave the star.
    pub(crate) fn build(
        &mut self,
        plan: &mut Plan,
        s: &Session,
        saved: &mut Saved,
        (system, star): (u32, &Star),
        country: u32,
    ) -> Result<(), OpError> {
        let condition = self.condition(s, country)?;
        let tables = match &mut self.tables {
            Some(tables) => tables,
            unread => unread.insert(Tables::of(&s.doc)?),
        };
        let design = self
            .designs
            .get(&country)
            .ok_or(OpError::UnknownCountry(country))?;
        let starbase = build(
            plan,
            s,
            saved,
            tables,
            (system, star),
            (country, design),
            &condition,
        )?;
        self.built.insert((country, starbase), condition);
        Ok(())
    }
}

/// Build the outpost. Returns its starbase.
fn build(
    plan: &mut Plan,
    s: &Session,
    saved: &mut Saved,
    tables: &mut Tables,
    (system, star): (u32, &Star),
    (country, design): (u32, &Design),
    condition: &Condition,
) -> Result<u32, OpError> {
    let doc = &s.doc;
    let Tables {
        starbases,
        ships,
        fleets,
        queues,
    } = tables;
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
        condition,
        built: &today(doc)?.to_string(),
        randomized: writes_randomized(doc),
        properties: fleet_kind_block(doc),
    };
    let row = Emitted::Record;
    write_slot(plan, doc, slots[0], starbases, row, |indent| {
        outpost.starbase_row(indent)
    })?;
    write_slot(plan, doc, slots[1], ships, row, |indent| {
        outpost.ship_row(indent)
    })?;
    write_slot(plan, doc, slots[2], fleets, row, |indent| {
        outpost.fleet_row(indent)
    })?;
    write_slot(plan, doc, slots[3], queues, row, |indent| {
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
    let losing = star.loser(country);
    // A station at the star keeps it its own country's.
    let controls = foreign.is_none() || losing.is_some();
    if let Some(other) = losing
        && is_live(doc, SavedTable::Country, other)?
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
    if controls {
        let new = missing(edit, keys::CONTROLLED_PLANETS, &[star.id])?;
        append(edit, &at::CONTROLLED_PLANETS, &new)?;
    }
    Ok(starbase)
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
pub(crate) struct Star {
    pub(crate) id: u32,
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

    /// The country the star's controller is taken from when `country` builds here.
    pub(crate) fn loser(&self, country: u32) -> Option<u32> {
        self.controller
            .filter(|&other| other != country && !self.stationed)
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

/// The condition of an empire's outpost when it has no other.
fn bare_hull() -> Condition {
    Condition {
        hitpoints: HITPOINTS.to_owned(),
        shield: None,
        armor: None,
        power: None,
    }
}

/// The lowest-numbered outpost of `country` the save holds, whose fleets are its own and
/// `handed`, with the condition of its station with nothing damaged, and of its fleet when the
/// station stands alone in it.
fn standing(
    s: &Session,
    country: u32,
    handed: &[u32],
) -> Result<Option<(u32, Condition)>, OpError> {
    let doc = &s.doc;
    let owned: HashSet<u32> = s
        .graph
        .owners
        .fleets
        .get(&country)
        .into_iter()
        .flatten()
        .chain(handed)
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
    for (id, ship, fleet) in stations {
        let Some(starbase) = live(doc, SavedTable::Starbase, id)? else {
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
        let condition = Condition {
            hitpoints,
            shield: whole(keys::MAX_SHIELD_HITPOINTS, keys::SHIELD_HITPOINTS),
            armor: whole(keys::MAX_ARMOR_HITPOINTS, keys::ARMOR_HITPOINTS),
            power,
        };
        return Ok(Some((id, condition)));
    }
    Ok(None)
}
