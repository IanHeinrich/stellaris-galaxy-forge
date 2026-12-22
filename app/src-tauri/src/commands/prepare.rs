//! Preparing the open scenario for a new game: what a set of choices would change, and the one
//! edit that writes them.

use std::sync::Arc;

use sgf_core::ops::Op;
use sgf_core::prepare::{PrepareOptions, Preview, RowChoice};
use sgf_core::session::Session;
use sgf_core::views::{Capabilities, ErrorKind, SgfError};
use sgf_gamedata::GameData;
use sgf_gamedata::prepare::preview;
use sgf_gamedata::special;
use tauri::{AppHandle, Runtime};

use super::scenario::{placed_bypasses, scenario_owners};
use super::{game_data, require, with_session};
use crate::views::{NewZone, PreparePreview, PreparedEdit, PreparedMap};

const PREPARE: &str = "errors.action.prepare";
const NOT_PREPARED: &str = "errors.app.not_prepared";

/// What `choices` under `options` would do to the open scenario: each row's systems, sorted by
/// the loaded game data, how many systems the one edit would change, the systems keeping the
/// space around seats clear makes plain, the systems the edit cuts off, and the seats and zones
/// it draws, and with `map` the map as the edit would leave it. A row left out of `choices` is
/// kept.
#[tauri::command]
pub async fn prepare_preview<R: Runtime>(
    app: AppHandle<R>,
    choices: Vec<RowChoice>,
    options: PrepareOptions,
    map: bool,
) -> Result<PreparePreview, SgfError> {
    let gd = game_data(&app, PREPARE)?;
    with_session(app, move |guard| {
        let session = require(guard.as_ref(), |c| c.prepare, NOT_PREPARED)?;
        let Preview {
            profile,
            rows,
            op,
            changes,
            kept_clear,
            cut_off,
            drawn,
        } = previewed(session, &gd, &choices, &options)?;
        let ops = op.as_ref().map_or_else(Vec::new, Op::names);
        let map = op
            .filter(|_| map)
            .map(|op| projected(session, &gd, op))
            .transpose()?;
        Ok(PreparePreview {
            profile,
            changes,
            ops: ops.into_iter().map(str::to_owned).collect(),
            cut_off,
            map,
            kept_clear,
            new_seats: drawn.seats,
            new_zones: drawn
                .zones
                .into_iter()
                .map(|(system, zone)| NewZone { system, zone })
                .collect(),
            seat_floor: drawn.seat_floor,
            rows,
        })
    })
    .await
}

/// Write `choices` under `options` over the open scenario as one `Batch`, one undo step, with how
/// many systems it changed; `None` when they change nothing. `options` are the default ones when
/// absent; the same options as a preview's give the edit it counted.
#[tauri::command]
pub async fn prepare_apply<R: Runtime>(
    app: AppHandle<R>,
    choices: Vec<RowChoice>,
    options: Option<PrepareOptions>,
) -> Result<Option<PreparedEdit>, SgfError> {
    let gd = game_data(&app, PREPARE)?;
    with_session(app, move |mut guard| {
        let session = require(guard.as_mut(), |c| c.prepare, NOT_PREPARED)?;
        let preview = previewed(session, &gd, &choices, &options.unwrap_or_default())?;
        let Some(op) = preview.op else {
            return Ok(None);
        };
        let result = session.apply(op)?;
        Ok(Some(PreparedEdit {
            edit: session.edit_result(result),
            changes: preview.changes,
        }))
    })
    .await
}

/// [`preview`], its refusal in the core's words.
fn previewed(
    session: &Session,
    gd: &GameData,
    choices: &[RowChoice],
    options: &PrepareOptions,
) -> Result<Preview, SgfError> {
    preview(session, gd, choices, options)
        .map_err(|refused| SgfError::new(ErrorKind::Op, refused.message()))
}

/// The map as `op` would leave the open scenario, read from a copy it is applied to.
fn projected(session: &Session, gd: &GameData, op: Op) -> Result<PreparedMap, SgfError> {
    let mut copy = session.clone();
    let result = copy.apply(op)?;
    let delta = copy.edit_result(result).delta;
    debug_assert!(
        delta.removed.is_empty() && delta.renumbered.is_empty(),
        "Prepare removed or renumbered systems: {:?} {:?}",
        delta.removed,
        delta.renumbered
    );
    let owners = Capabilities::of(copy.doc())
        .scripted_owners
        .then(|| Arc::unwrap_or_clone(scenario_owners(&copy, gd, None)));
    Ok(PreparedMap {
        systems: delta.systems,
        special: special::classify_session(&copy, Some(gd)).systems,
        owners,
        bypasses: placed_bypasses(&copy, Some(gd), None),
    })
}
