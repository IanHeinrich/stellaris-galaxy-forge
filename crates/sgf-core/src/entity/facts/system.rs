//! What a `galactic_object` entity says about itself.
//!
//! The system's name and position belong to the galaxy projection, which the map reads at
//! load; this reader covers what the inspector shows beside them.

use crate::cst::Node;
use crate::entity::facts::{Sheet, count, reference};
use crate::entity::views::EntityKind;
use crate::keys;
use crate::projections::read;

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct SystemFacts {
    pub star_class: String,
    pub initializer: String,
    /// Every body the system holds: `planet=` is written once per planet, not as a list.
    pub planets: Vec<u32>,
    pub init_parent: Option<u32>,
    pub sector: Option<u32>,
    pub inner_radius: Option<f64>,
    pub outer_radius: Option<f64>,
    /// The ids each list holds, in save order.
    pub starbases: Vec<u32>,
    pub megastructures: Vec<u32>,
    pub fleet_presence: Vec<u32>,
    pub hyperlanes: u32,
    pub ambient_objects: u32,
    pub flags: u32,
}

pub(crate) fn read(node: &Node, src: &[u8]) -> SystemFacts {
    SystemFacts {
        star_class: read::text(node, keys::STAR_CLASS, src),
        initializer: read::text(node, keys::INITIALIZER, src),
        planets: node
            .find_all(keys::PLANET, src)
            .filter_map(|p| p.scalar_str(src)?.parse().ok())
            .filter(|&id| id != crate::NULL_ID)
            .collect(),
        init_parent: reference(node, keys::INIT_PARENT, src),
        sector: reference(node, keys::SECTOR, src),
        inner_radius: read::scalar_f64(node, keys::INNER_RADIUS, src),
        outer_radius: read::scalar_f64(node, keys::OUTER_RADIUS, src),
        starbases: read::ids(node, keys::STARBASES, src),
        megastructures: read::ids(node, keys::MEGASTRUCTURES, src),
        fleet_presence: read::ids(node, keys::FLEET_PRESENCE, src),
        hyperlanes: count(node, keys::HYPERLANE, src),
        ambient_objects: count(node, keys::AMBIENT_OBJECT, src),
        flags: count(node, keys::FLAGS, src),
    }
}

pub(crate) fn sheet(facts: &SystemFacts) -> Sheet {
    let mut sheet = Sheet::default();
    sheet.fact(
        "core.field.star_class",
        &facts.star_class,
        &[keys::STAR_CLASS],
    );
    sheet.fact(
        "core.field.initializer",
        &facts.initializer,
        &[keys::INITIALIZER],
    );
    if let Some(parent) = facts.init_parent {
        sheet.reference(
            "core.field.initialised_from",
            EntityKind::System,
            parent,
            &[keys::INIT_PARENT],
        );
    }
    if let Some(sector) = facts.sector {
        sheet.reference(
            "core.field.sector",
            EntityKind::Sector,
            sector,
            &[keys::SECTOR],
        );
    }
    if let Some(radius) = facts.inner_radius {
        sheet.fact(
            "core.field.inner_radius",
            &radius.to_string(),
            &[keys::INNER_RADIUS],
        );
    }
    if let Some(radius) = facts.outer_radius {
        sheet.fact(
            "core.field.outer_radius",
            &radius.to_string(),
            &[keys::OUTER_RADIUS],
        );
    }
    sheet.entities(
        "core.field.planets",
        crate::as_u32(facts.planets.len()),
        EntityKind::Planet,
    );
    sheet.rows(
        "core.field.hyperlanes",
        facts.hyperlanes,
        &[keys::HYPERLANE],
        None,
    );
    sheet.rows(
        "core.field.starbases",
        crate::as_u32(facts.starbases.len()),
        &[keys::STARBASES],
        Some(EntityKind::Starbase),
    );
    sheet.rows(
        "core.field.megastructures",
        crate::as_u32(facts.megastructures.len()),
        &[keys::MEGASTRUCTURES],
        Some(EntityKind::Megastructure),
    );
    sheet.rows(
        "core.field.fleets_present",
        crate::as_u32(facts.fleet_presence.len()),
        &[keys::FLEET_PRESENCE],
        Some(EntityKind::Fleet),
    );
    sheet.rows(
        "core.field.ambient_objects",
        facts.ambient_objects,
        &[keys::AMBIENT_OBJECT],
        None,
    );
    sheet.rows("core.field.flags", facts.flags, &[keys::FLAGS], None);
    sheet
}
