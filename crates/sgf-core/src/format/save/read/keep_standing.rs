//! What stands in a save system that no kept system holds, counted.

use std::collections::BTreeMap;

use crate::as_u32;
use crate::cst::Node;
use crate::format::save::galaxy::starbases::station_fleet;
use crate::format::save::read::table_rows::{is_live, some_ids};
use crate::keys;
use crate::ops::OpError;
use crate::saved_system::LeftKind;
use crate::session::Session;
use crate::validate::links::Table;

/// What stands in `system`, whose entry is `entry`, besides its bodies, what is found on them and
/// its megastructures.
pub(super) fn standing(
    s: &Session,
    system: u32,
    (node, src): (&Node, &[u8]),
) -> Result<BTreeMap<LeftKind, u32>, OpError> {
    // One in a part of the save that can't be read is still there.
    let listed = |key: &str, table: Table| {
        let ids = some_ids(node, key, src).into_iter();
        as_u32(
            ids.filter(|&id| is_live(&s.doc, table, id).unwrap_or(true))
                .count(),
        )
    };
    let mut left = BTreeMap::from([
        (
            LeftKind::AstralRift,
            listed(keys::ASTRAL_RIFTS, Table::Rift),
        ),
        (
            LeftKind::AmbientObject,
            listed(keys::AMBIENT_OBJECT, Table::AmbientObject),
        ),
    ]);
    let details = s.details()?;
    let Some(raw) = details.raw(system) else {
        return Ok(left);
    };
    let mut stations = Vec::new();
    for starbase in &raw.starbases {
        stations.extend(station_fleet(&s.doc, starbase.id)?);
    }
    let fleets = raw.fleets.iter().filter(|f| !stations.contains(&f.id));
    let colonies = raw.planets.iter().filter(|p| p.colonised);
    left.extend([
        (LeftKind::Colony, as_u32(colonies.count())),
        (LeftKind::Starbase, as_u32(raw.starbases.len())),
        (LeftKind::Fleet, as_u32(fleets.count())),
        (LeftKind::Wormhole, as_u32(raw.wormholes.len())),
    ]);
    Ok(left)
}
