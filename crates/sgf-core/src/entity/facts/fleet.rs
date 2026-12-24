//! What a `fleet` entity says about itself.
//!
//! The fleet's activity is the single child key of `current_order`
//! (`survey_planet_order`, `orbit_planet_order`, ...); the target it names differs per
//! order, so only the shapes every order writes the same way resolve to a link.

use crate::cst::Node;
use crate::entity::facts::{Sheet, count, reference};
use crate::entity::views::{EntityAddr, EntityKind};
use crate::keys;
use crate::projections::name::NameTemplate;
use crate::projections::read;

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct FleetFacts {
    pub name: NameTemplate,
    pub name_key: String,
    pub ship_class: String,
    /// `ship_class` is `shipclass_military` or `shipclass_military_special`.
    pub military: bool,
    pub military_power: f64,
    pub hit_points: f64,
    /// The fleet's own ship ids, in save order.
    pub ships: Vec<u32>,
    /// `cached_disabled_ships`: ships knocked out by an event or in battle.
    pub disabled_ships: u32,
    pub stance: String,
    pub order: Option<FleetOrder>,
    /// `mia_from.origin`: the system the fleet is missing from.
    pub mia_from: Option<u32>,
    pub flags: u32,
    /// `is_boss`: a guardian.
    pub boss: bool,
    pub station: bool,
    /// `movement_manager.coordinate.origin`; the null id in hyperspace.
    pub system: Option<u32>,
}

/// The fleet's current order: the order's own key and, where the shape is common to
/// every order that writes it, what it is aimed at.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct FleetOrder {
    pub key: String,
    pub target: Option<EntityAddr>,
}

pub(crate) fn read(node: &Node, src: &[u8]) -> FleetFacts {
    FleetFacts {
        name: read::name(node, src),
        name_key: read::name_key(node, src),
        ship_class: read::text(node, keys::SHIP_CLASS, src),
        military: matches!(
            read::scalar(node, keys::SHIP_CLASS, src),
            Some("shipclass_military" | "shipclass_military_special")
        ),
        military_power: number(node, keys::MILITARY_POWER, src),
        hit_points: number(node, keys::HIT_POINTS, src),
        ships: read::ids(node, keys::SHIPS, src),
        disabled_ships: read::scalar_u32(node, keys::CACHED_DISABLED_SHIPS, src).unwrap_or(0),
        stance: read::text(node, keys::FLEET_STANCE, src),
        order: order(node, src),
        mia_from: node
            .find(keys::MIA_FROM, src)
            .and_then(|mia| reference(mia, keys::ORIGIN, src)),
        flags: count(node, keys::FLAGS, src),
        boss: set(node, keys::IS_BOSS, src),
        station: set(node, keys::STATION, src),
        system: node
            .find(keys::MOVEMENT_MANAGER, src)
            .and_then(|movement| read::origin(movement, src)),
    }
}

/// Whether the fleet has `key` set to yes: on itself as 3.x writes `station`, in `settings`, or
/// in `properties`, where 4.5 moved some of the settings.
fn set(node: &Node, key: &str, src: &[u8]) -> bool {
    let blocks = [keys::SETTINGS, keys::PROPERTIES].map(|block| node.find(block, src));
    [Some(node), blocks[0], blocks[1]]
        .into_iter()
        .flatten()
        .any(|block| read::scalar(block, key, src) == Some("yes"))
}

pub(crate) fn sheet(facts: &FleetFacts) -> Sheet {
    let mut sheet = Sheet::default();
    // A station's starbase or planet page says where it is, and a guardian's station has neither.
    if let Some(system) = facts.system.filter(|_| facts.boss || !facts.station) {
        let path = [keys::MOVEMENT_MANAGER, keys::COORDINATE, keys::ORIGIN];
        if system == crate::NULL_ID {
            sheet.reads("core.field.system", "core.value.hyperspace", &path);
        } else {
            sheet.reference("core.field.system", EntityKind::System, system, &path);
        }
    }
    sheet.fact(
        "core.field.ship_class",
        &facts.ship_class,
        &[keys::SHIP_CLASS],
    );
    if facts.military_power > 0.0 {
        sheet.fact(
            "core.field.military_power",
            &facts.military_power.to_string(),
            &[keys::MILITARY_POWER],
        );
    }
    if facts.hit_points > 0.0 {
        sheet.fact(
            "core.field.hit_points",
            &facts.hit_points.to_string(),
            &[keys::HIT_POINTS],
        );
    }
    if let Some(order) = &facts.order {
        // The order's own block is a level down, which `nodes` does not hold, so the row
        // badges `current_order` itself.
        sheet.aimed(
            "core.field.order",
            &order.key,
            order.target,
            &[keys::CURRENT_ORDER],
        );
    }
    sheet.fact("core.field.stance", &facts.stance, &[keys::FLEET_STANCE]);
    if let Some(mia) = facts.mia_from {
        sheet.reference(
            "core.field.missing_from",
            EntityKind::System,
            mia,
            &[keys::MIA_FROM, keys::ORIGIN],
        );
    }
    if facts.disabled_ships > 0 {
        sheet.fact(
            "core.field.disabled_ships",
            &facts.disabled_ships.to_string(),
            &[keys::CACHED_DISABLED_SHIPS],
        );
    }
    // The ships are a row, not rows: a 29 KB fleet lists tens of them and each is its own
    // entity, so the list is read only when it is opened.
    sheet.rows(
        "core.field.ships",
        crate::as_u32(facts.ships.len()),
        &[keys::SHIPS],
        Some(EntityKind::Ship),
    );
    sheet.rows("core.field.flags", facts.flags, &[keys::FLAGS], None);
    sheet
}

fn number(node: &Node, key: &str, src: &[u8]) -> f64 {
    read::scalar(node, key, src)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.0)
}

/// `current_order` holds exactly one child, whose key is the order.
fn order(node: &Node, src: &[u8]) -> Option<FleetOrder> {
    let block = node.find(keys::CURRENT_ORDER, src)?;
    let child = block.children().first()?;
    Some(FleetOrder {
        key: child.key_str(src)?.to_owned(),
        target: target(child, src),
    })
}

/// The entity an order names, for the shapes orders share: a planet, a fleet, the planet it
/// surveys or builds at, a scripted order's planet, or the system of a coordinate. An order
/// that hides its target elsewhere resolves to none.
fn target(order: &Node, src: &[u8]) -> Option<EntityAddr> {
    if let Some(planet) = reference(order, keys::PLANET, src) {
        return Some(EntityAddr::new(EntityKind::Planet, planet));
    }
    if let Some(fleet) = reference(order, keys::FLEET, src) {
        return Some(EntityAddr::new(EntityKind::Fleet, fleet));
    }
    let planet = planet_in(order, keys::DEPOSIT_HOLDER, "0", keys::ID, src)
        .or_else(|| planet_in(order, keys::TARGET, "planet", keys::REFERENCE, src));
    if let Some(planet) = planet {
        return Some(EntityAddr::new(EntityKind::Planet, planet));
    }
    let origin = read::origin(order, src).filter(|&id| id != crate::NULL_ID)?;
    Some(EntityAddr::new(EntityKind::System, origin))
}

/// The planet the order's `block` names under `id`, when its `type` is `planet`, which the two
/// blocks write differently.
fn planet_in(order: &Node, block: &str, planet: &str, id: &str, src: &[u8]) -> Option<u32> {
    let block = order.find(block, src)?;
    let named = read::scalar(block, keys::TYPE, src) == Some(planet);
    named.then(|| reference(block, id, src)).flatten()
}
