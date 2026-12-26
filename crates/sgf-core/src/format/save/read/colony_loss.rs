//! What goes with a colony's districts, and what a change of its planet's class takes of them.

use crate::as_u32;
use crate::cst::Node;
use crate::document::Document;
use crate::entity::ColonyLoss;
use crate::format::save::planet_entity;
use crate::format::save::read::colony::colony_of;
use crate::format::save::read::table_rows::{Found, live, some_id, some_ids};
use crate::keys;
use crate::ops::{ConvertedDistrict, DistrictChange, OpError};
use crate::overlay::Anchor;
use crate::projections::read;
use crate::validate::links::Table;

/// What the colony of planet `id` loses when its districts change as `districts` says; nothing
/// when it has none.
pub fn colony_loss(
    doc: &Document,
    id: u32,
    districts: &[DistrictChange],
) -> Result<ColonyLoss, OpError> {
    let (node, src) = planet_entity(doc, id)?;
    let held = Districts::read(doc, &node, src, districts)?;
    Ok(held.map_or_else(ColonyLoss::default, |held| held.lost))
}

/// A district that takes another type, and the level it has as one, if it says its level.
pub(crate) struct Converted<'a> {
    pub(crate) district: Anchor,
    pub(crate) to: &'a ConvertedDistrict,
    pub(crate) level: Option<u32>,
}

/// The districts queued in construction queue `queue` that a class change takes.
pub(crate) struct Queued {
    pub(crate) queue: Anchor,
    pub(crate) items: Vec<(Table, u32, Anchor)>,
}

/// The districts of a colony that a class change converts or takes.
pub(crate) struct Districts<'a> {
    pub(crate) colony: Anchor,
    pub(crate) converted: Vec<Converted<'a>>,
    pub(crate) gone: Vec<u32>,
    pub(crate) queued: Option<Queued>,
    /// The ones that go and all that stands on them.
    pub(crate) dead: Vec<(Table, u32, Anchor)>,
    pub(crate) lost: ColonyLoss,
}

impl<'a> Districts<'a> {
    /// The colony's on planet `planet`; `None` for one with no colony.
    pub(crate) fn read(
        doc: &Document,
        planet: &Node,
        planet_src: &[u8],
        changes: &'a [DistrictChange],
    ) -> Result<Option<Self>, OpError> {
        let Some(colony) = colony_of(doc, planet, planet_src) else {
            return Ok(None);
        };
        let Some(Found { anchor, node, src }) = live(doc, Table::Colony, colony)? else {
            return Ok(None);
        };
        let queued = match some_id(planet, keys::BUILD_QUEUE, planet_src) {
            Some(queue) => queued_districts(doc, queue, changes)?,
            None => None,
        };
        let mut converted = Vec::new();
        let mut gone = Vec::new();
        let mut levels = 0;
        let mut kept = false;
        for id in some_ids(&node, keys::DISTRICTS, src) {
            let Some(district) = live(doc, Table::District, id)? else {
                continue;
            };
            let kind = read::text(&district.node, keys::TYPE, district.src);
            let level = read::scalar_u32(&district.node, keys::LEVEL, district.src);
            match changes.iter().find(|change| change.from == kind) {
                Some(DistrictChange { to: None, .. }) => {
                    gone.push(id);
                    levels += level.unwrap_or(0);
                    continue;
                }
                Some(DistrictChange { to: Some(to), .. }) => {
                    let new = level.map(|level| to.level(level));
                    levels += level.unwrap_or(0).saturating_sub(new.unwrap_or(0));
                    converted.push(Converted {
                        district: district.anchor,
                        to,
                        level: new,
                    });
                }
                None => {}
            }
            kept = true;
        }
        let dead = district_records(doc, &gone)?;
        let lost = ColonyLoss {
            districts: levels,
            every_district: !gone.is_empty() && !kept,
            buildings: as_u32(dead_buildings(&dead).len()),
        };
        Ok(Some(Self {
            colony: anchor,
            converted,
            gone,
            queued,
            dead,
            lost,
        }))
    }
}

/// The live items of queue `queue` that build a district of a type `changes` takes; `None`
/// when it holds none.
fn queued_districts(
    doc: &Document,
    queue: u32,
    changes: &[DistrictChange],
) -> Result<Option<Queued>, OpError> {
    let Some(found) = live(doc, Table::Queue, queue)? else {
        return Ok(None);
    };
    let mut items = Vec::new();
    for id in some_ids(&found.node, keys::ITEMS, found.src) {
        let Some(item) = live(doc, Table::QueueItem, id)? else {
            continue;
        };
        let Some(build) = item.node.find(keys::BUILDABLE_DISTRICT, item.src) else {
            continue;
        };
        let kind = read::text(build, keys::DISTRICT, item.src);
        if (changes.iter()).any(|change| change.to.is_none() && change.from == kind) {
            items.push((Table::QueueItem, id, item.anchor));
        }
    }
    Ok((!items.is_empty()).then_some(Queued {
        queue: found.anchor,
        items,
    }))
}

/// The buildings among `dead`.
pub(crate) fn dead_buildings(dead: &[(Table, u32, Anchor)]) -> Vec<u32> {
    dead.iter()
        .filter(|(table, ..)| *table == Table::Building)
        .map(|&(_, id, _)| id)
        .collect()
}

/// The live ones of rows `ids` of `table`, each put in `dead` as a tombstone to write.
pub(crate) fn doomed<'d>(
    doc: &'d Document,
    dead: &mut Vec<(Table, u32, Anchor)>,
    table: Table,
    ids: &[u32],
) -> Result<Vec<Found<'d>>, OpError> {
    let mut out = Vec::new();
    for &id in ids {
        if let Some(found) = live(doc, table, id)? {
            dead.push((table, id, found.anchor));
            out.push(found);
        }
    }
    Ok(out)
}

/// `districts` and the zone slots, zones and buildings on them, as tombstones to write.
pub(crate) fn district_records(
    doc: &Document,
    districts: &[u32],
) -> Result<Vec<(Table, u32, Anchor)>, OpError> {
    let mut dead = Vec::new();
    let mut slots = Vec::new();
    let mut zones = Vec::new();
    for district in doomed(doc, &mut dead, Table::District, districts)? {
        slots.extend(some_ids(&district.node, keys::ZONE_SLOTS, district.src));
        zones.extend(some_ids(&district.node, keys::ZONES, district.src));
    }
    for slot in doomed(doc, &mut dead, Table::ZoneSlot, &slots)? {
        zones.extend(some_id(&slot.node, keys::ZONE, slot.src));
    }
    let mut buildings = Vec::new();
    for zone in doomed(doc, &mut dead, Table::Zone, &zones)? {
        buildings.extend(some_ids(&zone.node, keys::BUILDINGS, zone.src));
    }
    doomed(doc, &mut dead, Table::Building, &buildings)?;
    Ok(dead)
}
