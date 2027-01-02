//! What a save's tables say about the fleets that stand in one system.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use super::RawSystemDetails;
use super::extract::{loaded, loaded_or_added};
use crate::document::Document;
use crate::entity::facts;
use crate::entity::views::EntityKind;
use crate::format::save::galaxy::fleets;
use crate::projections::galaxy::{ProjectionError, Skipped};
use crate::projections::name::NameTemplate;
use crate::projections::read::{self, current_entity};
use crate::views::details::{FleetSummary, ShipSizeCount};
use crate::{as_u32, keys};

/// The `ship_size` of each ship asked for, through
/// `ships.<id>.ship_design_implementation` → `ship_design.<id>.growth_stages`.
pub(super) struct ShipSizes<'d> {
    doc: &'d Document,
    /// The sizes of the growth stages of each design a ship asked for is built to.
    stages: HashMap<u32, Vec<String>>,
}

impl<'d> ShipSizes<'d> {
    pub(super) fn new(doc: &'d Document) -> Self {
        Self {
            doc,
            stages: HashMap::new(),
        }
    }

    /// The size of ship `ship`, which stands in system `system`.
    fn of(&mut self, ship: u32, system: u32, skipped: &mut Skipped) -> Option<String> {
        let read = loaded_or_added(self.doc, EntityKind::Ship, keys::SHIPS, ship);
        let (node, src) = skipped.keep_in(&[system], read).flatten()?;
        let implementation = node.find(keys::SHIP_DESIGN_IMPLEMENTATION, src)?;
        let design = read::scalar_u32(implementation, keys::DESIGN, src)?;
        let stages = match self.stages.entry(design) {
            Entry::Occupied(known) => known.into_mut(),
            Entry::Vacant(unknown) => {
                let stages = skipped.keep(growth_stages(self.doc, design));
                unknown.insert(stages.unwrap_or_default())
            }
        };
        let stage = read::scalar_u32(implementation, keys::GROWTH_STAGE, src).unwrap_or(0);
        let stage = usize::try_from(stage).unwrap_or(0);
        stages.get(stage).or_else(|| stages.first()).cloned()
    }
}

/// The `ship_size` of each growth stage of design `id`.
fn growth_stages(doc: &Document, id: u32) -> Result<Vec<String>, ProjectionError> {
    let Some((node, src)) = loaded(doc, keys::SHIP_DESIGN, id)? else {
        return Ok(Vec::new());
    };
    let Some(stages) = node.find(keys::GROWTH_STAGES, src) else {
        return Ok(Vec::new());
    };
    Ok(stages
        .children()
        .iter()
        .filter_map(|stage| Some(read::scalar(stage, keys::SHIP_SIZE, src)?.to_owned()))
        .collect())
}

/// A fleet system `system` lists but the `fleet` table lacks, or whose entry can't be read, is
/// still present, as an empty one.
pub(super) fn fleet_summary(
    doc: &Document,
    system: u32,
    fleet: u32,
    owner: Option<u32>,
    ship_sizes: &mut ShipSizes<'_>,
    skipped: &mut Skipped,
) -> FleetSummary {
    let mut summary = FleetSummary {
        id: fleet,
        name: NameTemplate::default(),
        name_key: String::new(),
        owner,
        military: false,
        military_power: 0.0,
        ships: 0,
        planet_killer: false,
        disabled_ships: 0,
        ship_sizes: Vec::new(),
        order: None,
        works: Vec::new(),
        at: None,
        heading: None,
        boss: false,
        station: false,
        orbits: None,
    };
    let Some(anchor) = fleets::record(doc, EntityKind::Fleet, fleet) else {
        return summary;
    };
    let read = current_entity(doc, keys::FLEET, u64::from(fleet), anchor);
    let Some((node, src)) = skipped.keep_in(&[system], read).flatten() else {
        return summary;
    };
    place(&mut summary, fleets::movement(&node, src, system));
    let facts = facts::fleet::read(&node, src);
    summary.boss = facts.boss;
    summary.station = facts.station;
    summary.name = facts.name;
    summary.name_key = facts.name_key;
    summary.military = facts.military;
    summary.military_power = facts.military_power;
    summary.disabled_ships = facts.disabled_ships;
    summary.order = facts.order.map(|o| o.key);
    let ships = facts.ships;
    summary.ships = as_u32(ships.len());
    for &ship in &ships {
        let Some(key) = ship_sizes.of(ship, system, skipped) else {
            continue;
        };
        match summary.ship_sizes.iter_mut().find(|s| s.key == key) {
            Some(size) => size.count += 1,
            None => summary.ship_sizes.push(ShipSizeCount { key, count: 1 }),
        }
    }
    if summary.military_power == 0.0 {
        summary.planet_killer = ships.iter().any(|&ship| carries_planet_killer(doc, ship));
    }
    summary
}

fn place(summary: &mut FleetSummary, movement: fleets::Movement) {
    summary.at = movement.at;
    summary.heading = movement.heading;
    summary.orbits = movement.orbits;
}

/// Read again where each of system `id`'s fleets stands, from the bytes now standing for it.
pub(super) fn refresh_fleets(
    doc: &Document,
    id: u32,
    details: &mut RawSystemDetails,
    skipped: &mut Skipped,
) {
    for fleet in &mut details.fleets {
        let Some(anchor) = fleets::record(doc, EntityKind::Fleet, fleet.id) else {
            continue;
        };
        let read = current_entity(doc, keys::FLEET, u64::from(fleet.id), anchor);
        if let Some((node, src)) = skipped.keep_in(&[id], read).flatten() {
            place(fleet, fleets::movement(&node, src, id));
        }
    }
}

/// Whether the ship entity's text names a `PLANET_KILLER` component slot.
fn carries_planet_killer(doc: &Document, ship: u32) -> bool {
    fleets::record(doc, EntityKind::Ship, ship)
        .and_then(|anchor| doc.current(anchor).ok())
        .is_some_and(|text| memchr::memmem::find(text, b"PLANET_KILLER").is_some())
}
