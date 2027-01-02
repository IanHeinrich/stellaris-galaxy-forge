//! The empires of the open save: their government, resources and map knowledge, the ops that move
//! a pre-FTL civilisation to another age and take it out of the galaxy, and the ones that give an
//! empire a precursor and take it back.

use sgf_core::entity;
use sgf_core::message::Message;
use sgf_core::ops::Op;
use sgf_core::views::details::ResourceAmount;
use sgf_core::views::heaven::WarInHeaven;
use sgf_core::views::{ErrorKind, MapKnowledge, SgfError};
use sgf_gamedata::empires::empire_precursor::{EmpirePrecursor, PrecursorPlanetChoice};
use sgf_gamedata::empires::precursor_intros::IntroError;
use sgf_gamedata::generate::layouts::SaveFacts;
use sgf_gamedata::views::{
    DiplomacyView, FederationView, GovernmentView, Powers, RelicsView, ResearchView, Standings,
    WarView, federation_view, powers, standings, war_view,
};
use tauri::{AppHandle, Manager, Runtime};

use super::{game_data, opened, with_open, with_session};
use crate::state::game_data::GameDataState;
use crate::views::EmpirePrecursors;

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

/// What save country `id` has researched and how each technology stands for it when game data is
/// loaded. `None` for a country that researches nothing, such as a space creature; `not_found` on
/// a scenario.
#[tauri::command]
pub async fn get_research<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
) -> Result<Option<ResearchView>, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    with_open(app, move |session| {
        Ok(match gd {
            Some(gd) => gd.research_view(session, id)?,
            None => {
                entity::get_technologies(session.doc(), id)?.map(ResearchView::without_game_data)
            }
        })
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

/// The `SetPreFtlAge` moving country `country` to `age` with what the game brings with that
/// age, for `apply_op`. See `Op::SetPreFtlAge` for what applying it refuses.
#[tauri::command]
pub async fn pre_ftl_age_op<R: Runtime>(
    app: AppHandle<R>,
    country: u32,
    age: String,
) -> Result<Op, SgfError> {
    let gd = game_data(&app, "errors.action.set_pre_ftl_age")?;
    with_open(app, move |session| {
        Ok(gd.set_pre_ftl_age(session, country, &age).op)
    })
    .await
}

/// The `DeletePreFtl` taking country `country` out of the galaxy and leaving its homeworld as a
/// civilisation that destroys itself does, for `apply_op`. See `Op::DeletePreFtl` for what
/// applying it refuses.
#[tauri::command]
pub async fn nuke_pre_ftl_op<R: Runtime>(app: AppHandle<R>, country: u32) -> Result<Op, SgfError> {
    let gd = game_data(&app, "errors.action.leave_tomb_world")?;
    with_open(app, move |session| {
        Ok(gd.delete_pre_ftl(session, country, true).op)
    })
    .await
}

/// What each human empire of the open save holds of the install's precursors, as
/// `GameData::empire_precursor` judges it, every precursor the install defines with why its
/// intro cannot give one, if it cannot, and what it places on a planet, and the precursors
/// the galaxy has given to the one empire they can have. Without game data no empire's
/// precursors are read and nothing is offered or taken; a scenario has no human empire.
#[tauri::command]
pub async fn get_empire_precursors<R: Runtime>(
    app: AppHandle<R>,
) -> Result<EmpirePrecursors, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    with_open(app, move |session| {
        let humans = session.graph().player_countries.iter().copied();
        Ok(match gd {
            Some(gd) => EmpirePrecursors {
                empires: humans
                    .map(|country| gd.empire_precursor(session, country))
                    .collect(),
                offers: gd.precursor_offers(),
                taken: gd.taken_precursors(session),
            },
            None => EmpirePrecursors {
                empires: humans
                    .map(|country| EmpirePrecursor {
                        country,
                        held: None,
                    })
                    .collect(),
                offers: Vec::new(),
                taken: Vec::new(),
            },
        })
    })
    .await
}

/// The planets of the open save that precursor `precursor`'s start can go on for country
/// `country`, as `GameData::precursor_planets` reads them: nearest the country's capital
/// first, each with why `AddPrecursor` would refuse it. Empty when the start places nothing.
#[tauri::command]
pub async fn get_precursor_planets<R: Runtime>(
    app: AppHandle<R>,
    country: u32,
    precursor: String,
) -> Result<Vec<PrecursorPlanetChoice>, SgfError> {
    let gd = game_data(&app, "errors.action.list_precursor_planets")?;
    with_open(app, move |session| {
        Ok(gd.precursor_planets(session, country, &precursor)?)
    })
    .await
}

/// The `AddPrecursor` giving country `country` precursor `precursor`, as the install's intro
/// leaves it, what it places on a planet going on planet `body`, for `apply_op`; refused when
/// the intro cannot be read or does what the op cannot write. See `Op::AddPrecursor` for what
/// applying it refuses.
#[tauri::command(async)]
pub fn add_precursor_op<R: Runtime>(
    app: AppHandle<R>,
    country: u32,
    precursor: String,
    body: Option<u32>,
) -> Result<Op, SgfError> {
    let gd = game_data(&app, "errors.action.give_precursor")?;
    gd.add_precursor_on(country, &precursor, body)
        .map_err(refused)
}

/// The `RemovePrecursor` taking precursor `precursor` from country `country`, for `apply_op`;
/// refused as [`add_precursor_op`] is. See `Op::RemovePrecursor` for what applying it refuses.
#[tauri::command(async)]
pub fn remove_precursor_op<R: Runtime>(
    app: AppHandle<R>,
    country: u32,
    precursor: String,
) -> Result<Op, SgfError> {
    let gd = game_data(&app, "errors.action.take_precursor")?;
    gd.remove_precursor(country, &precursor).map_err(refused)
}

fn refused(error: IntroError) -> SgfError {
    SgfError::new(ErrorKind::Op, error.message())
}

/// The relics of save country `id` and of the other empires, with what each relic does for it when
/// game data is loaded. `None` for a country that researches nothing, such as a space creature;
/// `not_found` on a scenario.
#[tauri::command]
pub async fn get_relics<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
) -> Result<Option<RelicsView>, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    with_open(app, move |session| {
        Ok(match gd {
            Some(gd) => gd.relics_view(session, id)?,
            None => RelicsView::without_game_data(session, id)?,
        })
    })
    .await
}

/// How save country `id` stands with the empires it has met, in the game's words when game data is
/// loaded. `None` for a country that is no empire, such as an enclave; `not_found` on a scenario.
#[tauri::command]
pub async fn get_diplomacy<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
) -> Result<Option<DiplomacyView>, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    with_open(app, move |session| {
        Ok(match gd {
            Some(gd) => gd.diplomacy_view(session, id)?,
            None => DiplomacyView::without_game_data(session, id)?,
        })
    })
    .await
}

/// The wars, federations and fallen empires of the open save, in the game's words when game data is
/// loaded. A scenario has none.
#[tauri::command]
pub async fn get_powers<R: Runtime>(app: AppHandle<R>) -> Result<Powers, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    with_open(app, move |session| Ok(powers(session, gd.as_deref()))).await
}

/// The fallen empires of the open save and how far its War in Heaven is; none on a scenario.
#[tauri::command]
pub async fn get_war_in_heaven<R: Runtime>(app: AppHandle<R>) -> Result<WarInHeaven, SgfError> {
    with_open(app, move |session| {
        Ok(entity::get_war_in_heaven(session.doc(), session.graph()))
    })
    .await
}

/// How the empires of the open save stand with each other, in blocs and two by two.
#[tauri::command]
pub async fn get_standings<R: Runtime>(app: AppHandle<R>) -> Result<Standings, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    with_open(app, move |session| Ok(standings(session, gd.as_deref()))).await
}

/// War `id` of the open save; `not_found` for one that is not there, as after an edit ended it.
#[tauri::command]
pub async fn get_war<R: Runtime>(app: AppHandle<R>, id: u32) -> Result<WarView, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    with_open(app, move |session| {
        war_view(session, id, gd.as_deref()).ok_or_else(|| gone("errors.app.no_war"))
    })
    .await
}

/// Federation `id` of the open save; `not_found` for one that is not there.
#[tauri::command]
pub async fn get_federation<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
) -> Result<FederationView, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    with_open(app, move |session| {
        federation_view(session, id, gd.as_deref()).ok_or_else(|| gone("errors.app.no_federation"))
    })
    .await
}

fn gone(message: &'static str) -> SgfError {
    SgfError::new(ErrorKind::NotFound, Message::new(message))
}
