//! Deleting a megastructure from the open save, with what the install says its dismantle
//! takes back, deleting a ring world whole, with the flags the install says each ring
//! leaves, and the types a megastructure may change to.

use sgf_core::ops::{BodyMarks, Op};
use sgf_core::views::{EditResult, SgfError};
use sgf_gamedata::construction::body_marks::{type_choices, with_body_marks};
use tauri::{AppHandle, Manager, Runtime};

use super::{with_open, with_session};
use crate::state::GameDataState;

/// Delete megastructure row `megastructure` of the open save as one `DeleteMegastructure`,
/// taking back the modifiers, deposits and owner counters its type's dismantle removes.
/// Without game data, or for a type the install does not define, it is deleted with nothing
/// taken back.
#[tauri::command]
pub async fn delete_megastructure<R: Runtime>(
    app: AppHandle<R>,
    megastructure: u32,
) -> Result<EditResult, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    with_session(app, move |mut guard| {
        let mut session = guard.as_mut().ok_or_else(SgfError::no_session)?;
        let dismantle = gd.as_ref().and_then(|gd| {
            let kind = session
                .save("errors.doing.read_megastructure_type")
                .ok()?
                .megastructure_kind(megastructure)?;
            let dismantle = gd.megastructures.get(&kind)?.dismantle.clone();
            (!dismantle.is_empty()).then_some(dismantle)
        });
        let op = Op::DeleteMegastructure {
            megastructure,
            dismantle,
            marks: BodyMarks::default(),
        };
        let op = with_body_marks(gd.as_deref(), &session, op);
        let result = session.apply(op)?;
        Ok(session.edit_result(result))
    })
    .await
}

/// Delete every ring world of system `system` of the open save as one `DeleteRingWorld`,
/// taking the flags each ring's chain sets as the install lays it out. Without game data the
/// system loses the base game's ring's flags.
#[tauri::command]
pub async fn delete_ring_world<R: Runtime>(
    app: AppHandle<R>,
    system: u32,
) -> Result<EditResult, SgfError> {
    let rings = app
        .state::<GameDataState>()
        .loaded()
        .map(|gd| gd.ring_flags().to_vec());
    with_session(app, move |mut guard| {
        let mut session = guard.as_mut().ok_or_else(SgfError::no_session)?;
        let result = session.apply(Op::DeleteRingWorld {
            system,
            radius: None,
            rings,
        })?;
        Ok(session.edit_result(result))
    })
    .await
}

/// The types megastructure row `megastructure` of the open save may change to, its own
/// included: every stage of its type's build chain and of the chains linked to it. Empty
/// without game data, in a document that is not a save, or for a row the save does not hold.
#[tauri::command]
pub async fn get_megastructure_type_choices<R: Runtime>(
    app: AppHandle<R>,
    megastructure: u32,
) -> Result<Vec<String>, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    with_open(app, move |session| {
        Ok(gd
            .map(|gd| type_choices(&gd, session, megastructure))
            .unwrap_or_default())
    })
    .await
}
