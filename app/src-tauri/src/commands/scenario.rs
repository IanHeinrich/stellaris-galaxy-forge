//! What the loaded scripts say about systems: territories, bypasses and details.

use std::sync::{Arc, MutexGuard};

use sgf_core::format::scenario::placed::Placed;
use sgf_core::message::Message;
use sgf_core::session::{Session, SessionError};
use sgf_core::views::details::{ClassRolls, SystemDetails};
use sgf_core::views::{Capabilities, ErrorKind, SgfError};
use sgf_gamedata::GameData;
use sgf_gamedata::scripts::{
    ScenarioBypasses, ScenarioOwners, ScenarioSystem, SystemScripts, bypasses::add_flagged_pairs,
};
use sgf_gamedata::special::{self, SpecialSystems};
use sgf_gamedata::views::SystemRoll;
use tauri::{AppHandle, Manager, Runtime};

use super::{game_data, opened, with_open, with_scenario, with_session};
use crate::state::GameDataState;

#[tauri::command]
pub async fn get_special_systems<R: Runtime>(
    app: AppHandle<R>,
) -> Result<SpecialSystems, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    with_open(app, move |session| {
        Ok(special::classify_session(session, gd.as_deref()))
    })
    .await
}

/// Who owns each scenario system at galaxy generation, read from the loaded scripts.
/// `None` on a save or without game data.
#[tauri::command]
pub async fn get_scenario_owners<R: Runtime>(
    app: AppHandle<R>,
) -> Result<Option<ScenarioOwners>, SgfError> {
    let owners = with_scenario(app, |session, gd, state, generation| {
        Some(scenario_owners(session, gd, Some((state, generation))))
    })
    .await?;
    Ok(owners.map(|owners| (*owners).clone()))
}

/// The wormholes and gateways the initializers and the day-one events place, read from the
/// loaded scripts, and the wormhole pairs Paint a Galaxy's star flags name, which its
/// own day-one event joins. `None` on a save; without game data only the flagged pairs.
#[tauri::command]
pub async fn get_scenario_bypasses<R: Runtime>(
    app: AppHandle<R>,
) -> Result<Option<ScenarioBypasses>, SgfError> {
    with_open(app.clone(), move |session| {
        if !Capabilities::of(session.doc()).scripts {
            return Ok(None);
        }
        let game_data = app.state::<GameDataState>();
        Ok(Some(match game_data.snapshot() {
            Some((generation, gd)) => {
                placed_bypasses(session, Some(&gd), Some((&game_data, generation)))
            }
            None => placed_bypasses(session, None, None),
        }))
    })
    .await
}

/// The scripts that reach one scenario system: its initializer chain, and everything in the
/// loaded game data that references what the chain sets. `None` on a save, without game data,
/// or for an unknown system.
#[tauri::command]
pub async fn get_system_scripts<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
) -> Result<Option<SystemScripts>, SgfError> {
    with_scenario(app, move |session, gd, state, generation| {
        let system = session.system(id)?;
        let effect = session.scenario_system_effect(id);
        let mut scripts = gd.system_scripts(
            id,
            ScenarioSystem::initializer_of(&system.initializer),
            effect,
        );
        scripts.attach_territory(&scenario_owners(session, gd, Some((state, generation))));
        Some(scripts)
    })
    .await
}

/// Details of each id that is a system, in the order given; resolved through the
/// install's definitions when game data is loaded, else by guessing from the keys.
///
/// A scenario holds no details sections: a system's planets, resources, megastructures,
/// dig sites and starbase are what its initializer defines, with the ruins and ambient
/// objects its own `effect` block places. A system gets a record when the install defines
/// its initializer, with empty lists if the initializer places nothing. A system whose
/// initializer is `random`, empty or not defined gets none.
#[tauri::command]
pub async fn get_system_details<R: Runtime>(
    app: AppHandle<R>,
    ids: Vec<u32>,
) -> Result<Vec<SystemDetails>, SgfError> {
    with_session(app.clone(), move |guard| {
        details_for(guard, &app.state::<GameDataState>(), &ids)
    })
    .await
}

/// Details of each of `ids` that is a system of the open document, from where the document
/// keeps them. The lock is let go before the details are resolved.
fn details_for(
    guard: MutexGuard<'_, Option<Session>>,
    gd_state: &GameDataState,
    ids: &[u32],
) -> Result<Vec<SystemDetails>, SgfError> {
    let session = opened(&guard)?;
    let capabilities = Capabilities::of(session.doc());
    if capabilities.scripts {
        let Some((generation, gd)) = gd_state.snapshot() else {
            return Ok(Vec::new());
        };
        let owners = scenario_owners(session, &gd, Some((gd_state, generation)));
        let initializers: Vec<(u32, String, Vec<Placed>)> = ids
            .iter()
            .filter_map(|&id| {
                let key = session.system(id)?.initializer.clone();
                let effect = session.scenario_system_placements(id);
                Some((
                    id,
                    key,
                    effect.map(|(_, placed)| placed).unwrap_or_default(),
                ))
            })
            .collect();
        drop(guard);
        return Ok(initializers
            .iter()
            .filter_map(|(id, key, effect)| {
                gd.scenario_system_details(*id, key, Some(&owners), effect)
            })
            .collect());
    }
    if !capabilities.details {
        return Ok(Vec::new());
    }
    let gd = gd_state.loaded();
    let details = session.details().map_err(SessionError::from)?;
    let stars: Vec<(u32, String)> = ids
        .iter()
        .filter_map(|&id| Some((id, session.system(id)?.star_class.clone())))
        .collect();
    drop(guard);
    let resolver = sgf_gamedata::resolver(gd.as_deref());
    Ok(stars
        .iter()
        .filter_map(|(id, star)| {
            let mut resolved = details.resolve(*id, resolver, gd.is_some())?;
            if let Some(gd) = gd.as_deref() {
                gd.resolve_save_bodies(&mut resolved, star);
            }
            Some(resolved)
        })
        .collect())
}

/// What `body` of scenario system `system` rolls once the game gives it `class`, worked out
/// as for a body whose block names that class. Refused on a save, without game data, and when
/// the body cannot be `class`.
#[tauri::command]
pub async fn get_class_rolls<R: Runtime>(
    app: AppHandle<R>,
    system: u32,
    body: u32,
    class: String,
) -> Result<ClassRolls, SgfError> {
    let gd = game_data(&app, "errors.action.show_rolls")?;
    with_session(app, move |guard| {
        let session = opened(&guard)?;
        if !Capabilities::of(session.doc()).rolled_layout {
            return Err(SgfError::new(
                ErrorKind::Op,
                Message::new("errors.app.not_rolled"),
            ));
        }
        let initializer = session
            .system(system)
            .ok_or_else(|| {
                SgfError::not_found(
                    Message::new("core.entity_hash.system").arg("id", system.to_string()),
                )
            })?
            .initializer
            .clone();
        drop(guard);
        Ok(gd.class_rolls(&initializer, body, &class)?)
    })
    .await
}

/// Roll `roll` of scenario system `id`: where each body its details list lands, or, when the
/// game rolls its planets, placeholder planets inside `within`. The same system and roll give
/// the same answer. Empty on a save, whose bodies stand where the save puts them, and without
/// game data.
#[tauri::command]
pub async fn get_system_roll<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
    roll: u32,
    within: f64,
) -> Result<SystemRoll, SgfError> {
    with_session(app.clone(), move |guard| {
        let gd = app.state::<GameDataState>().loaded();
        roll_for(guard, gd.as_deref(), id, roll, within)
    })
    .await
}

/// Roll `roll` of system `id` of the open document, when the document rolls its bodies. The lock
/// is let go before the roll.
fn roll_for(
    guard: MutexGuard<'_, Option<Session>>,
    gd: Option<&GameData>,
    id: u32,
    roll: u32,
    within: f64,
) -> Result<SystemRoll, SgfError> {
    let session = opened(&guard)?;
    let none = SystemRoll::none(id, roll);
    if !Capabilities::of(session.doc()).rolled_layout {
        return Ok(none);
    }
    let (Some(gd), Some(system)) = (gd, session.system(id)) else {
        return Ok(none);
    };
    let (initializer, star_class) = (system.initializer.clone(), system.star_class.clone());
    drop(guard);
    Ok(gd.system_roll(id, &initializer, &star_class, roll, within))
}

/// Where a reading of every scenario system is kept between commands: the game data's state and
/// the generation it was read for. A copy of the document passes none, so it never takes the
/// open document's slot.
pub(super) type Cache<'a> = Option<(&'a GameDataState, u64)>;

/// Who owns each scenario system, computed from every system at once and kept in `cache` until
/// the game data or the scenario changes, so a per-system command need not recompute it.
pub(super) fn scenario_owners(
    session: &Session,
    gd: &GameData,
    cache: Cache<'_>,
) -> Arc<ScenarioOwners> {
    ScenarioSystem::of_session(session, |systems, digest| match cache {
        Some((state, generation)) => state
            .owners
            .get_or_compute(generation, digest, || gd.scenario_owners(systems)),
        None => Arc::new(gd.scenario_owners(systems)),
    })
}

/// What `get_scenario_bypasses` answers for `session`: the bypasses the initializers and the
/// day-one events place by `gd`, kept in `cache` on the same terms as the owners, and the
/// wormhole pairs Paint a Galaxy's star flags name. Without game data only the flagged pairs.
pub(super) fn placed_bypasses(
    session: &Session,
    gd: Option<&GameData>,
    cache: Cache<'_>,
) -> ScenarioBypasses {
    let mut bypasses = match gd {
        Some(gd) => ScenarioSystem::of_session(session, |systems, digest| match cache {
            Some((state, generation)) => {
                (*state
                    .bypasses
                    .get_or_compute(generation, digest, || gd.scenario_bypasses(systems)))
                .clone()
            }
            None => gd.scenario_bypasses(systems),
        }),
        None => ScenarioBypasses::default(),
    };
    add_flagged_pairs(&mut bypasses, &session.graph().bypasses);
    bypasses
}
