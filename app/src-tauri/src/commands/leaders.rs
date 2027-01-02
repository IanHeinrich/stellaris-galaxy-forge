//! The leaders and species of the open save: who an empire has and may hire, the ops that change
//! them, and the portraits they are drawn with.

use std::sync::Arc;

use sgf_core::entity;
use sgf_core::ops::{NewLeader, Op};
use sgf_core::session::Session;
use sgf_core::views::SgfError;
use sgf_core::views::leader_roster::LeaderCandidates;
use sgf_core::views::leaders::{LeaderFace, LeaderView};
use sgf_core::views::species::{EmpireSpecies, SpeciesView};
use sgf_gamedata::empires::paragons::ParagonChoice;
use sgf_gamedata::empires::{leader_offer, leader_roll};
use tauri::{AppHandle, Manager, Runtime, State};

use super::{blocking, game_data, with_open};
use crate::state::game_data::GameDataState;

/// The living leaders save country `id` owns: its ruler, its council, the others and its
/// envoys, each by level and then name, with the portrait to draw them with and the trait that makes
/// them immortal when game data is loaded; `not_found` on a scenario.
#[tauri::command]
pub async fn get_leaders<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
) -> Result<Vec<LeaderView>, SgfError> {
    with_open(app.clone(), move |session| {
        let mut leaders = entity::get_leaders(session.doc(), session.graph(), id)?;
        from_install(&app, session, id, &mut leaders);
        Ok(leaders)
    })
    .await
}

/// Gives `leaders` of country `id` what the install says of each, their portrait and the trait that
/// makes them immortal, when game data is loaded.
fn from_install<R: Runtime>(
    app: &AppHandle<R>,
    session: &Session,
    id: u32,
    leaders: &mut [LeaderView],
) {
    if let Some(gd) = app.state::<GameDataState>().loaded() {
        let empire = entity::get_leader_empire(session.doc(), id, leaders);
        gd.resolve_leader_faces(leaders, &empire);
        gd.resolve_immortal_leaders(leaders, &empire);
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

/// The species among save country `id`'s pops, its founder species first and then most pops first,
/// each with the portrait to draw it with when game data is loaded; `not_found` on a scenario.
#[tauri::command]
pub async fn get_empire_species<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
) -> Result<Vec<EmpireSpecies>, SgfError> {
    with_open(app.clone(), move |session| {
        let mut species = entity::get_empire_species(session.doc(), id)?;
        if let Some(gd) = app.state::<GameDataState>().loaded() {
            gd.resolve_species_faces(&mut species);
        }
        Ok(species)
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

/// The living leaders save country `id` may hire, in file order, and the day the game rolled
/// them, with the portraits `get_leaders` gives; `not_found` on a scenario.
#[tauri::command]
pub async fn get_leader_candidates<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
) -> Result<LeaderCandidates, SgfError> {
    with_open(app.clone(), move |session| {
        let mut pool = entity::get_leader_candidates(session.doc(), id)?;
        from_install(&app, session, id, &mut pool.leaders);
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
    if let Ok(gd) = &gd {
        let reading = Arc::clone(gd);
        blocking(move || reading.read_recruits()).await?;
    }
    with_open(app, move |session| {
        Ok(leader_roll::roll_new_leader(
            &*gd?, session, id, &class, seed,
        )?)
    })
    .await
}
