//! Who runs each starbase: `starbase_mgr.starbases.<id>.station` → `ships.<id>.fleet` →
//! `country.fleets_manager.owned_fleets`. Shared by the save's galaxy reader (a system
//! belongs to whoever holds its first starbase) and its details projection.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::cst::Node;
use crate::document::Document;
use crate::entity::views::EntityKind;
use crate::format::save::added::{row, row_anchor};
use crate::format::save::galaxy::fleets::record;
use crate::format::save::galaxy::systems::sector_owners;
use crate::format::save::records_in;
use crate::keys;
use crate::ops::Subject;
use crate::overlay::Anchor;
use crate::projections::galaxy::{Owners, ProjectionError, Skipped, Station};
use crate::projections::read::{self, RawCountry};
use crate::validate::links::Table;
use crate::validate::unread;

/// Ship `ship`, a starbase's `station`, as its entity now stands, with its bytes; `None`
/// when the save holds no such ship.
pub(crate) fn station_ship(
    doc: &Document,
    ship: u32,
) -> Result<Option<(Node, &[u8])>, ProjectionError> {
    match record(doc, EntityKind::Ship, ship) {
        Some(anchor) => read::current_entity(doc, keys::SHIPS, u64::from(ship), anchor),
        None => Ok(None),
    }
}

/// The station that ship `ship` is.
fn station_of(doc: &Document, ship: u32) -> Result<Station, ProjectionError> {
    let fleet =
        station_ship(doc, ship)?.and_then(|(node, src)| read::scalar_u32(&node, keys::FLEET, src));
    Ok(Station { ship, fleet })
}

/// The ship that starbase `starbase`'s entry now names as its station.
fn station_named(doc: &Document, starbase: u32) -> Result<Option<u32>, ProjectionError> {
    let row = row(doc, Table::Starbase, starbase)?;
    Ok(row.and_then(|row| read::scalar_u32(&row.node, keys::STATION, row.src)))
}

/// The fleet of the ship that is starbase `starbase`'s station.
pub(crate) fn station_fleet(doc: &Document, starbase: u32) -> Result<Option<u32>, ProjectionError> {
    let Some(ship) = station_named(doc, starbase)? else {
        return Ok(None);
    };
    Ok(station_of(doc, ship)?.fleet)
}

/// Ship `ship`'s station, in no fleet when the ship can't be read, which is listed in `skipped`.
fn readable_station(doc: &Document, ship: u32, skipped: &mut Skipped) -> Station {
    skipped
        .keep(station_of(doc, ship))
        .unwrap_or(Station { ship, fleet: None })
}

/// The countries whose entries can't be read.
fn unread_countries(skipped: &Skipped) -> Vec<u32> {
    let places = skipped.all().map(|skip| skip.error.place());
    places
        .filter(|(section, _)| *section == keys::COUNTRY)
        .filter_map(|(_, id)| u32::try_from(id?).ok())
        .collect()
}

/// The fleets that `country`, whose entry can't be read, still says it owns. What they hold is not
/// unowned.
fn fleets_named(doc: &Document, country: u32) -> Vec<u32> {
    let anchor = row_anchor(doc, Table::Country, country).ok().flatten();
    let bytes = anchor.and_then(|at| doc.current(at).ok());
    let owned = bytes.and_then(|bytes| unread::block(bytes, keys::OWNED_FLEETS));
    Vec::from_iter(unread::ids_after(owned.unwrap_or_default(), keys::FLEET))
}

/// Everything a save's owners resolve through, as the document stands.
pub(super) fn owners(doc: &Document, countries: &[RawCountry], skipped: &mut Skipped) -> Owners {
    let mut fleets: BTreeMap<u32, Vec<u32>> = countries
        .iter()
        .map(|c| (c.id, c.owned_fleets.clone()))
        .collect();
    for country in unread_countries(skipped) {
        fleets.insert(country, fleets_named(doc, country));
    }
    let mut stations = HashMap::new();
    for (starbase, raw) in read::stations(doc, skipped) {
        if let Some(ship) = raw.ship {
            stations.insert(starbase, readable_station(doc, ship, skipped));
        }
    }
    Owners::new(sector_owners(doc, skipped), fleets, stations)
}

/// Read again the sectors and stations among `touched`, whose countries' fleets are already
/// in `owners`, and who runs each starbase when a country or a station is among them. Only
/// the `sectors` table is read whole, being small.
pub(super) fn refresh_owners(
    owners: &mut Owners,
    doc: &Document,
    touched: &[Subject],
    skipped: &mut Skipped,
) {
    if records_in(doc, touched, keys::SECTORS).next().is_some() {
        skipped.forget(keys::SECTORS);
        owners.sectors = sector_owners(doc, skipped);
    }
    let mut stale = ids_in(doc, touched, keys::STARBASE_MGR);
    // An added row taken back leaves no id in its slot.
    if records_in(doc, touched, keys::STARBASE_MGR).any(Anchor::is_inserted)
        && let Some(loaded) = skipped.keep(doc.inner_index(keys::STARBASE_MGR)).flatten()
    {
        let known = owners.stations.keys().copied();
        stale.extend(known.filter(|&id| loaded.entity(keys::STARBASES, u64::from(id)).is_none()));
    }
    let ships = ids_in(doc, touched, keys::SHIPS);
    stale.extend(
        owners
            .stations
            .iter()
            .filter(|(_, station)| ships.contains(&station.ship))
            .map(|(&starbase, _)| starbase),
    );
    for &starbase in &stale {
        skipped.forget_entry(keys::STARBASE_MGR, starbase);
        match skipped.keep(station_named(doc, starbase)).flatten() {
            Some(ship) => {
                let station = readable_station(doc, ship, skipped);
                owners.stations.insert(starbase, station)
            }
            None => owners.stations.remove(&starbase),
        };
    }
    if !stale.is_empty() || touched.iter().any(|s| matches!(s, Subject::Country(_))) {
        owners.derive_starbases();
    }
}

/// The ids of the records of `section` among `touched`, as loaded and as they now stand: a
/// tombstone's slot can be written over with an entity of another id.
fn ids_in(doc: &Document, touched: &[Subject], section: &str) -> BTreeSet<u32> {
    records_in(doc, touched, section)
        .flat_map(|anchor| {
            let loaded = match anchor {
                Anchor::Original(span) => Some(span.slice(doc.original())),
                Anchor::Inserted { .. } => None,
            };
            [loaded, doc.current(anchor).ok()]
        })
        .flatten()
        .filter_map(entry_id)
        .collect()
}

/// The id the `<id>=` entry `bytes` hold opens with.
fn entry_id(bytes: &[u8]) -> Option<u32> {
    let id = bytes.split(|&b| b == b'=').next()?;
    std::str::from_utf8(id).ok()?.trim().parse().ok()
}
