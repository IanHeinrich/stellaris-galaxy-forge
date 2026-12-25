//! Reading the open document: a system, one entity's bytes, search, and where save planets
//! may move, and copies of them to paste, and the op that renumbers a wormhole pair.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use sgf_core::entity::{
    self, EntityAddr, EntityKind, EntitySchema, EntitySource, EntityView, PlanetPage,
};
use sgf_core::message::Message;
use sgf_core::ops::{NewBody, Op};
use sgf_core::projections::galaxy::GalaxyGraph;
use sgf_core::session::{Session, SessionError};
use sgf_core::views::details::{ResourceAmount, SystemDetails};
use sgf_core::views::leader_roster::{LeaderCandidates, NewLeader};
use sgf_core::views::leaders::{LeaderFace, LeaderView};
use sgf_core::views::species::{EmpireSpecies, SpeciesView};
use sgf_core::views::{
    MapKnowledge, OrbitPlacement, PlanetMoveCheck, PlanetMoveTargets, SearchResult, SgfError,
    SystemDetail,
};
use sgf_gamedata::GameData;
use sgf_gamedata::layouts::SaveFacts;
use sgf_gamedata::leader_offer;
use sgf_gamedata::leader_roll;
use sgf_gamedata::paragons::ParagonChoice;
use sgf_gamedata::special::{self, SpecialKind};
use sgf_gamedata::views::GovernmentView;
use tauri::{AppHandle, Manager, Runtime, State};

use super::{blocking, game_data, opened, with_open, with_session};
use crate::state::{GameDataState, SpecialLabels};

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

/// A save body's own Overview; `not_found` on a scenario, whose planets have no entities. With
/// game data loaded it says what the body's colony loses in each class it may become.
#[tauri::command]
pub async fn get_planet_page<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
) -> Result<PlanetPage, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    with_open(app, move |session| {
        let mut page = entity::get_planet_page(session.doc(), id)?;
        if let Some(gd) = gd {
            page.class_losses = gd.class_losses(session.doc(), &page)?;
        }
        Ok(page)
    })
    .await
}

/// What save country `id` has of each resource, in file order, or `None` for a country that
/// keeps none; `not_found` on a scenario.
#[tauri::command]
pub async fn get_stored_resources<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
) -> Result<Option<Vec<ResourceAmount>>, SgfError> {
    with_open(app, move |session| {
        Ok(entity::get_stored_resources(session.doc(), id)?)
    })
    .await
}

/// The living leaders save country `id` owns: its ruler, its council, the others and its
/// envoys, each by level and then name, with the portrait to draw them with when game data is
/// loaded; `not_found` on a scenario.
#[tauri::command]
pub async fn get_leaders<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
) -> Result<Vec<LeaderView>, SgfError> {
    with_open(app.clone(), move |session| {
        let mut leaders = entity::get_leaders(session.doc(), session.graph(), id)?;
        with_faces(&app, session, id, &mut leaders);
        Ok(leaders)
    })
    .await
}

/// Gives `leaders` of country `id` the portrait to draw each with, when game data is loaded.
fn with_faces<R: Runtime>(
    app: &AppHandle<R>,
    session: &Session,
    id: u32,
    leaders: &mut [LeaderView],
) {
    if let Some(gd) = app.state::<GameDataState>().loaded() {
        let empire = entity::get_leader_empire(session.doc(), id, leaders);
        gd.resolve_leader_faces(leaders, &empire);
    }
}

/// The page of save species `id`: its traits, its pops by empire and the other species of its
/// family; `not_found` on a scenario.
#[tauri::command]
pub async fn get_species<R: Runtime>(app: AppHandle<R>, id: u32) -> Result<SpeciesView, SgfError> {
    with_open(app, move |session| {
        Ok(entity::get_species(session.doc(), id)?)
    })
    .await
}

/// The portrait to draw a species with, by what `get_species` answered of it; `None` without game
/// data, and for a species with no portrait to draw.
#[tauri::command(async)]
pub fn get_species_face(
    game_data: State<'_, GameDataState>,
    id: u32,
    portrait: String,
    class: Option<String>,
    gender: Option<String>,
) -> Option<LeaderFace> {
    let gd = game_data.loaded()?;
    gd.species_face(id, portrait, class, gender)
}

/// The species among save country `id`'s pops, its founder species first and then most pops first;
/// `not_found` on a scenario.
#[tauri::command]
pub async fn get_empire_species<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
) -> Result<Vec<EmpireSpecies>, SgfError> {
    with_open(app, move |session| {
        Ok(entity::get_empire_species(session.doc(), id)?)
    })
    .await
}

/// The government and ethics of save country `id`, with whether it meets what each civic asks
/// when game data is loaded. `None` for a country without them, such as a space creature;
/// `not_found` on a scenario.
#[tauri::command]
pub async fn get_government<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
) -> Result<Option<GovernmentView>, SgfError> {
    with_session(app.clone(), move |guard| {
        let session = opened(&guard)?;
        let Some(held) = entity::get_government(session.doc(), id)? else {
            return Ok(None);
        };
        let save = SaveFacts::read(session);
        drop(guard);
        let gd = app.state::<GameDataState>().loaded();
        Ok(Some(match gd {
            Some(gd) => gd.government_view(held, &save),
            None => GovernmentView::without_game_data(held),
        }))
    })
    .await
}

/// The op that sets leader `leader` of country `country` to `level`, for `apply_op`. With game data
/// loaded it carries the first of the trait picks a raise brings, rolled the same each time: see
/// `leader_offer::leader_level_op`. What the op refuses is found when it is applied.
#[tauri::command]
pub async fn leader_level_op<R: Runtime>(
    app: AppHandle<R>,
    country: u32,
    leader: u32,
    level: u32,
) -> Result<Op, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    with_open(app, move |session| {
        Ok(leader_offer::leader_level_op(
            gd.as_deref(),
            session,
            country,
            leader,
            level,
        )?)
    })
    .await
}

/// How much of `systems`, or of the whole galaxy without them, save country `id` has visited and
/// surveyed: see `Session::map_knowledge`. A scenario holds no countries, so every id is refused
/// there.
#[tauri::command]
pub async fn get_map_knowledge<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
    systems: Option<Vec<u32>>,
) -> Result<MapKnowledge, SgfError> {
    with_open(app, move |session| {
        Ok(session.map_knowledge(id, systems.as_deref())?)
    })
    .await
}

/// The living leaders save country `id` may hire, in file order, and the day the game rolled
/// them, with the portraits `get_leaders` gives; `not_found` on a scenario.
#[tauri::command]
pub async fn get_leader_candidates<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
) -> Result<LeaderCandidates, SgfError> {
    with_open(app.clone(), move |session| {
        let mut pool = entity::get_leader_candidates(session.doc(), id)?;
        with_faces(&app, session, id, &mut pool.leaders);
        Ok(pool)
    })
    .await
}

/// Every paragon the install and its mods define, as the open save has them and country
/// `country` can take them: see `GameData::paragon_choices`. None without game data; a scenario
/// has none of them.
#[tauri::command]
pub async fn get_paragons<R: Runtime>(
    app: AppHandle<R>,
    country: u32,
) -> Result<Vec<ParagonChoice>, SgfError> {
    let Some(gd) = app.state::<GameDataState>().loaded() else {
        return Ok(Vec::new());
    };
    // The first call reads scripts, which no other command should wait on the session for.
    let reading = Arc::clone(&gd);
    let views = blocking(move || reading.paragon_views()).await?;
    with_open(app, move |session| {
        Ok(gd.paragon_choices(views, session, country)?)
    })
    .await
}

/// The op that surveys every body of `systems` for save country `country`, or takes its survey
/// off them, for `apply_op`: see `Session::survey_op`.
#[tauri::command]
pub async fn survey_op<R: Runtime>(
    app: AppHandle<R>,
    country: u32,
    systems: Vec<u32>,
    surveyed: bool,
) -> Result<Op, SgfError> {
    with_open(app, move |session| {
        Ok(session.survey_op(country, &systems, surveyed)?)
    })
    .await
}

/// A leader of `class` rolled from `seed` for country `id`, for `AddLeader`: see
/// `leader_roll::roll_new_leader`. `None` for a class the install doesn't define and a country
/// that takes no leaders; `not_found` on a scenario, and a refusal without game data.
#[tauri::command]
pub async fn roll_new_leader<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
    class: String,
    seed: u64,
) -> Result<Option<NewLeader>, SgfError> {
    let gd = game_data(&app, "errors.action.add_leader");
    with_open(app, move |session| {
        Ok(leader_roll::roll_new_leader(
            &*gd?, session, id, &class, seed,
        )?)
    })
    .await
}

/// Save body `id` and its moons as the details of a system that lists only them, for a body
/// its system's details don't list: the system the body names, else `system`. Resolved
/// through the install's definitions when game data is loaded, else by guessing from the
/// keys. `None` for a scenario, and for a planet the save doesn't hold.
#[tauri::command]
pub async fn get_unlisted_body<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
    system: u32,
) -> Result<Option<SystemDetails>, SgfError> {
    with_session(app.clone(), move |guard| {
        let session = opened(&guard)?;
        let gd = app.state::<GameDataState>().loaded();
        let resolver = sgf_gamedata::resolver(gd.as_deref());
        let Some(mut alone) = session
            .unlisted_body(id, system, resolver, gd.is_some())
            .map_err(SessionError::from)?
        else {
            return Ok(None);
        };
        let star = session
            .system(alone.id)
            .map(|s| s.star_class.clone())
            .unwrap_or_default();
        drop(guard);
        if let Some(gd) = gd.as_deref() {
            gd.resolve_save_bodies(&mut alone, &star);
        }
        Ok(Some(alone))
    })
    .await
}

/// Where the save planets `planets` may move together, and which of them cannot move.
#[tauri::command]
pub async fn planet_move_targets<R: Runtime>(
    app: AppHandle<R>,
    planets: Vec<u32>,
) -> Result<PlanetMoveTargets, SgfError> {
    with_open(app, move |session| {
        Ok(session
            .save("errors.doing.move_planets")?
            .planet_move_targets(&planets))
    })
    .await
}

/// Why moving `planets` to system `to` would be refused, or else the colonies and stations
/// it takes into another country's system. The session is left as it was.
#[tauri::command]
pub async fn planet_move_check<R: Runtime>(
    app: AppHandle<R>,
    planets: Vec<u32>,
    to: u32,
    at: Option<OrbitPlacement>,
) -> Result<PlanetMoveCheck, SgfError> {
    with_open(app, move |session| {
        Ok(session
            .save("errors.doing.move_planets")?
            .planet_move_check(&planets, to, at))
    })
    .await
}

/// The op that moves `planets` to system `to`, for `apply_op`.
#[tauri::command]
pub async fn planet_move_op<R: Runtime>(
    app: AppHandle<R>,
    planets: Vec<u32>,
    to: u32,
    at: Option<OrbitPlacement>,
) -> Result<Op, SgfError> {
    with_open(app, move |session| {
        Ok(session
            .save("errors.doing.move_planets")?
            .planet_move_op(&planets, to, at)?)
    })
    .await
}

/// The save bodies `bodies` as specs the app keeps to paste, each planet with its moons.
#[tauri::command]
pub async fn copy_bodies<R: Runtime>(
    app: AppHandle<R>,
    bodies: Vec<u32>,
) -> Result<Vec<NewBody>, SgfError> {
    with_open(app, move |session| {
        Ok(session
            .save("errors.doing.copy_planets")?
            .copy_bodies(&bodies)?)
    })
    .await
}

/// The op that pastes `copies` into system `system`, a single copy at `at` when given, for
/// `apply_op`.
#[tauri::command]
pub async fn paste_bodies_op<R: Runtime>(
    app: AppHandle<R>,
    system: u32,
    copies: Vec<NewBody>,
    at: Option<OrbitPlacement>,
) -> Result<Op, SgfError> {
    with_open(app, move |session| {
        Ok(session
            .save("errors.doing.paste_planets")?
            .paste_bodies_op(system, &copies, at)?)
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
