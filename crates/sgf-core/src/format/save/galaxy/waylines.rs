//! Reading a save's `waystation_networks` table through the starbases the systems own.

use std::collections::HashMap;

use crate::NULL_ID;
use crate::document::Document;
use crate::format::save::added::Row;
use crate::keys;
use crate::overlay::Anchor;
use crate::projections::galaxy::{Skipped, Waystation};
use crate::projections::read;

/// Every network's waystations as it now lists them, sorted by network then system. A starbase
/// no system lists is skipped: nothing locates it on the map.
pub(super) fn extract(
    doc: &Document,
    starbase_system: &HashMap<u32, u32>,
    skipped: &mut Skipped,
) -> Vec<Waystation> {
    let mut networks = Vec::new();
    for entity in doc.index().entities(keys::WAYSTATION_NETWORKS) {
        let anchor = Anchor::Original(entity.stmt);
        let read = read::current_entity(doc, keys::WAYSTATION_NETWORKS, entity.id, anchor);
        let read = skipped.keep(read).flatten();
        if let (Some((node, src)), Ok(network)) = (read, u32::try_from(entity.id)) {
            networks.push((network, read::ids(&node, keys::WAYSTATIONS, src)));
        }
    }
    located(networks, starbase_system)
}

/// Add the starbases that `system`, a `galactic_object` row, lists, each by the first system
/// that lists it.
pub(super) fn add_starbases(starbase_system: &mut HashMap<u32, u32>, system: &Row) {
    for starbase in read::ids(&system.node, keys::STARBASES, system.src) {
        if starbase != NULL_ID {
            starbase_system.entry(starbase).or_insert(system.id);
        }
    }
}

/// The waystations of `networks`, each with its starbases, by the system listing each.
fn located(networks: Vec<(u32, Vec<u32>)>, starbase_system: &HashMap<u32, u32>) -> Vec<Waystation> {
    let mut waystations: Vec<Waystation> = networks
        .into_iter()
        .flat_map(|(network, starbases)| starbases.into_iter().map(move |s| (network, s)))
        .filter_map(|(network, starbase)| {
            let &system = starbase_system.get(&starbase)?;
            Some(Waystation {
                system,
                starbase,
                network,
            })
        })
        .collect();
    waystations.sort_by_key(|w| (w.network, w.system, w.starbase));
    waystations
}
