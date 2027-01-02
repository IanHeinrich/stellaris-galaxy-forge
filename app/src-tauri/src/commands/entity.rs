//! Reading the open document: a system, one entity's bytes and search, and the op that renumbers
//! a wormhole pair.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use sgf_core::entity::{self, EntityAddr, EntityKind, EntitySchema, EntitySource, EntityView};
use sgf_core::message::Message;
use sgf_core::ops::Op;
use sgf_core::projections::galaxy::GalaxyGraph;
use sgf_core::views::{SearchResult, SgfError, SystemDetail};
use sgf_gamedata::GameData;
use sgf_gamedata::special::{self, SpecialKind};
use tauri::{AppHandle, Manager, Runtime};

use super::with_open;
use crate::state::game_data::{GameDataState, SpecialLabels};

#[tauri::command]
pub async fn get_system<R: Runtime>(app: AppHandle<R>, id: u32) -> Result<SystemDetail, SgfError> {
    with_open(app, move |session| {
        SystemDetail::of(session.graph(), id).ok_or_else(|| {
            SgfError::not_found(Message::new("core.entity_hash.system").arg("id", id.to_string()))
        })
    })
    .await
}

/// One level of an entity's current bytes: the children at `path`, with what an op changed.
#[tauri::command]
pub async fn get_entity<R: Runtime>(
    app: AppHandle<R>,
    addr: EntityAddr,
    path: Vec<String>,
) -> Result<EntityView, SgfError> {
    with_open(app, move |session| {
        Ok(entity::get_entity(session.doc(), addr, &path)?)
    })
    .await
}

/// An entity's current bytes with the ranges an op changed.
#[tauri::command]
pub async fn get_entity_source<R: Runtime>(
    app: AppHandle<R>,
    addr: EntityAddr,
) -> Result<EntitySource, SgfError> {
    with_open(app, move |session| {
        Ok(entity::get_entity_source(session.doc(), addr)?)
    })
    .await
}

/// The op that writes the save's wormhole pair between systems `a` and `b` again at fresh
/// ids, for `apply_op`: see `SaveQueries::renumber_wormhole_op`.
#[tauri::command]
pub async fn renumber_wormhole_op<R: Runtime>(
    app: AppHandle<R>,
    a: u32,
    b: u32,
) -> Result<Op, SgfError> {
    with_open(app, move |session| {
        Ok(session
            .save("errors.doing.renumber_wormhole")?
            .renumber_wormhole_op(a, b)?)
    })
    .await
}

/// The fields the Data tab labels for a kind; unknown keys render raw.
#[tauri::command]
pub fn get_entity_schema(kind: EntityKind) -> EntitySchema {
    entity::get_entity_schema(kind)
}

/// Hits carry the localised name when game data is loaded, which also lets a system match
/// on its special kinds.
#[tauri::command]
pub async fn search<R: Runtime>(
    app: AppHandle<R>,
    query: String,
    limit: usize,
) -> Result<SearchResult, SgfError> {
    with_open(app.clone(), move |session| {
        let game_data = app.state::<GameDataState>();
        let snapshot = game_data.snapshot();
        let gd = snapshot.as_ref().map(|(_, gd)| gd);
        let resolve = |key: &str| gd.and_then(|gd| gd.loc.get(key));
        let kinds = snapshot
            .as_ref()
            .map(|(generation, gd)| special_labels(session.graph(), gd, &game_data, *generation))
            .unwrap_or_default();
        let special = |id: u32| kinds.get(&id).cloned().unwrap_or_default();
        Ok(session.search(&query, limit, &resolve, &special))
    })
    .await
}

/// Each special system's kinds by their labels, kept until the game data or a system's
/// initializer or flags change, so a query typed a letter at a time classifies once.
fn special_labels(
    graph: &GalaxyGraph,
    gd: &GameData,
    state: &GameDataState,
    generation: u64,
) -> Arc<SpecialLabels> {
    state
        .special_labels
        .get_or_compute(generation, classified_from(graph), || {
            special::classify(graph, Some(gd))
                .systems
                .into_iter()
                .map(|s| (s.id, s.kinds.into_iter().filter_map(searchable).collect()))
                .collect()
        })
}

/// What classifying a system reads of it: its id, initializer and flags.
fn classified_from(graph: &GalaxyGraph) -> u64 {
    let mut hasher = DefaultHasher::new();
    for system in graph.systems.values() {
        system.id.hash(&mut hasher);
        system.initializer.hash(&mut hasher);
        system.flags.hash(&mut hasher);
    }
    hasher.finish()
}

/// `Unique` names every hand-written system, so it is not something to search for.
fn searchable(kind: SpecialKind) -> Option<&'static str> {
    (kind != SpecialKind::Unique).then(|| kind.label())
}
