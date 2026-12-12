//! Giving an empire of the open save a precursor: what its human empires hold, which
//! precursors the install's intros can give, and the ops that give one and take it back.

use sgf_core::ops::Op;
use sgf_core::views::{ErrorKind, SgfError};
use sgf_gamedata::empire_precursor::{EmpirePrecursor, HeldPrecursor};
use sgf_gamedata::precursor_intros::IntroError;
use tauri::{AppHandle, Manager, Runtime};

use super::{game_data, with_open};
use crate::state::GameDataState;
use crate::views::EmpirePrecursors;

/// What each human empire of the open save holds of the install's precursors, as
/// `GameData::empire_precursor` judges it, and every precursor the install defines with why
/// its intro cannot give one, if it cannot. Without game data each empire is `Unread` and
/// nothing is offered; a scenario has no human empire.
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
            },
            None => EmpirePrecursors {
                empires: humans
                    .map(|country| EmpirePrecursor {
                        country,
                        held: HeldPrecursor::Unread,
                    })
                    .collect(),
                offers: Vec::new(),
            },
        })
    })
    .await
}

/// The `AddPrecursor` giving country `country` precursor `precursor`, as the install's intro
/// leaves it, for `apply_op`; refused when the intro cannot be read or does what the op
/// cannot write. See `Op::AddPrecursor` for what applying it refuses.
#[tauri::command(async)]
pub fn add_precursor_op<R: Runtime>(
    app: AppHandle<R>,
    country: u32,
    precursor: String,
) -> Result<Op, SgfError> {
    let gd = game_data(&app, "give an empire a precursor")?;
    gd.add_precursor(country, &precursor).map_err(refused)
}

/// The `RemovePrecursor` taking precursor `precursor` from country `country`, for `apply_op`;
/// refused as [`add_precursor_op`] is. See `Op::RemovePrecursor` for what applying it refuses.
#[tauri::command(async)]
pub fn remove_precursor_op<R: Runtime>(
    app: AppHandle<R>,
    country: u32,
    precursor: String,
) -> Result<Op, SgfError> {
    let gd = game_data(&app, "take a precursor from an empire")?;
    gd.remove_precursor(country, &precursor).map_err(refused)
}

fn refused(error: IntroError) -> SgfError {
    SgfError::new(ErrorKind::Op, error.to_string())
}
