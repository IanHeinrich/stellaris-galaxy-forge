//! Reading a save's `waystation_networks` table through the starbases the systems own.

use std::collections::HashMap;

use crate::NULL_ID;
use crate::document::Document;
use crate::entity::views::EntityKind;
use crate::format::save::added::{Table, rows};
use crate::format::save::entity_at;
use crate::keys;
use crate::overlay::Anchor;
use crate::projections::galaxy::{ProjectionError, Waystation};
use crate::projections::read;
use crate::scan::Index;

/// Every network's waystations, sorted by network then system. A starbase no system
/// lists is skipped: nothing locates it on the map.
pub(super) fn extract(
    index: &Index,
    src: &[u8],
    starbase_system: &HashMap<u32, u32>,
) -> Result<Vec<Waystation>, ProjectionError> {
    let mut networks = Vec::new();
    for entity in index.entities(keys::WAYSTATION_NETWORKS) {
        let Some(node) = read::entity_node(entity, src, keys::WAYSTATION_NETWORKS)? else {
            continue;
        };
        let Ok(network) = u32::try_from(entity.id) else {
            continue;
        };
        networks.push((network, read::ids(&node, keys::WAYSTATIONS, src)));
    }
    Ok(located(networks, starbase_system))
}

/// [`extract`] from the networks and the systems as the document now holds them.
pub(super) fn extract_current(doc: &Document) -> Result<Vec<Waystation>, ProjectionError> {
    let mut starbase_system = HashMap::new();
    for system in rows(doc, Table::Entity(EntityKind::System))? {
        for starbase in read::ids(&system.node, keys::STARBASES, system.src) {
            if starbase != NULL_ID {
                starbase_system.entry(starbase).or_insert(system.id);
            }
        }
    }
    let mut networks = Vec::new();
    for entity in doc.index().entities(keys::WAYSTATION_NETWORKS) {
        let anchor = Anchor::Original(entity.stmt);
        let current = entity_at(doc, anchor).map_err(|source| ProjectionError::Entity {
            section: keys::WAYSTATION_NETWORKS,
            id: entity.id,
            source,
        })?;
        if let (Some((node, src)), Ok(network)) = (current, u32::try_from(entity.id)) {
            networks.push((network, read::ids(&node, keys::WAYSTATIONS, src)));
        }
    }
    Ok(located(networks, &starbase_system))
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
