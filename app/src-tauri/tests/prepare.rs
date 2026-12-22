//! Preparing a scenario for a new game end to end, through the mock runtime: the sample save
//! opened as a scenario, its systems sorted by the real install, a preset previewed and applied
//! as one undo step.
use serde_json::{Value, json};
use sgf_app_lib::views::{PreparePreview, PreparedEdit};
use sgf_core::export::ScenarioProfile;
use sgf_core::prepare::{PreparePreset, PrepareRow};
use sgf_core::views::{EditResult, ErrorKind, OpenResult};
use sgf_gamedata::scripts::{ScenarioBypasses, ScenarioOwners};
use sgf_gamedata::special::SpecialSystems;

use crate::common;
use common::{SAMPLE, SAMPLE_45, game_data_webview, invoke, kind, open, webview};

/// `preset`'s choices on a plain map, which the sample opens as unless told otherwise.
fn choices(preset: PreparePreset) -> Value {
    json!(preset.choices(ScenarioProfile::Plain))
}

/// The arguments both commands take for `preset`, the space around seats kept clear and no map
/// asked for.
fn args(preset: PreparePreset) -> Value {
    json!({ "choices": choices(preset), "options": options(0), "map": false })
}

fn options(seed: u64) -> Value {
    json!({ "clear_around_seats": true, "seed": seed })
}

fn preview(
    w: &tauri::WebviewWindow<tauri::test::MockRuntime>,
    preset: PreparePreset,
) -> PreparePreview {
    invoke(w, "prepare_preview", args(preset)).expect("preview")
}

#[test]
fn prepare_needs_game_data_and_an_open_scenario() {
    let w = webview();
    let opened: OpenResult =
        invoke(&w, "open_as_scenario", json!({ "path": SAMPLE })).expect("open as scenario");
    assert!(opened.galaxy.systems.len() > 1);
    let refused = invoke::<PreparePreview>(&w, "prepare_preview", args(PreparePreset::Faithful))
        .expect_err("no game data to sort the systems by");
    assert_eq!(refused.kind, ErrorKind::Op);
    assert!(
        refused.message.to_string().contains("load game data"),
        "{}",
        refused.message
    );

    let Some(w) = game_data_webview() else {
        return;
    };
    let faithful = args(PreparePreset::Faithful);
    assert_eq!(
        kind(invoke::<PreparePreview>(
            &w,
            "prepare_preview",
            faithful.clone()
        )),
        ErrorKind::NoSession
    );
    open(&w, SAMPLE);
    assert_eq!(
        kind(invoke::<PreparePreview>(
            &w,
            "prepare_preview",
            faithful.clone()
        )),
        ErrorKind::Op,
        "a save is not prepared"
    );
    assert_eq!(
        kind(invoke::<Option<PreparedEdit>>(
            &w,
            "prepare_apply",
            faithful
        )),
        ErrorKind::Op
    );
    invoke::<OpenResult>(&w, "open_as_scenario", json!({ "path": SAMPLE })).expect("open");
    let unoffered = invoke::<PreparePreview>(
        &w,
        "prepare_preview",
        json!({
            "choices": [{ "row": "empire_seats", "choice": "plain" }],
            "options": options(0),
            "map": false,
        }),
    )
    .expect_err("seats offer no plain system");
    assert_eq!(unoffered.kind, ErrorKind::Op);
}

#[test]
fn a_preset_previews_its_changes_and_applies_them_as_one_undo_step() {
    let Some(w) = game_data_webview() else {
        return;
    };
    let opened: OpenResult =
        invoke(&w, "open_as_scenario", json!({ "path": SAMPLE })).expect("open as scenario");

    let faithful = preview(&w, PreparePreset::Faithful);
    assert_eq!(faithful.profile, ScenarioProfile::Plain);
    assert_eq!(faithful.changes, 0);
    assert!(faithful.ops.is_empty(), "{:?}", faithful.ops);
    let rows: Vec<PrepareRow> = faithful.rows.iter().map(|r| r.row).collect();
    assert_eq!(rows, PrepareRow::ALL);
    let names = faithful
        .rows
        .iter()
        .find(|r| r.row == PrepareRow::SystemNames);
    assert_eq!(
        names.map(|r| r.systems.len()),
        Some(opened.galaxy.systems.len())
    );
    let nothing: Option<PreparedEdit> =
        invoke(&w, "prepare_apply", args(PreparePreset::Faithful)).expect("apply faithful");
    assert!(nothing.is_none(), "Faithful changes nothing");

    let fresh = preview(&w, PreparePreset::FreshStart);
    assert!(fresh.changes > 0, "{}", fresh.changes);
    assert_eq!(fresh.ops, ["SetInitializer", "SetHomeSystem"]);
    assert_eq!(
        fresh.rows, faithful.rows,
        "the rows do not depend on the choices"
    );
    let prepared: PreparedEdit =
        invoke::<Option<PreparedEdit>>(&w, "prepare_apply", args(PreparePreset::FreshStart))
            .expect("apply fresh start")
            .expect("an edit");
    assert_eq!(prepared.changes, fresh.changes);
    let applied = prepared.edit;
    assert!(applied.dirty);
    assert_eq!(applied.history.undo.len(), 1, "one undo step");
    assert_eq!(
        applied.entry.description.to_string(),
        format!("Prepared {} systems for a new game", fresh.changes)
    );
    assert_eq!(preview(&w, PreparePreset::FreshStart).changes, 0);

    let undone: EditResult = invoke::<Option<EditResult>>(&w, "undo", json!({}))
        .expect("undo")
        .expect("something to undo");
    assert!(undone.history.undo.is_empty());
    assert_eq!(
        preview(&w, PreparePreset::FreshStart).changes,
        fresh.changes
    );
}

#[test]
fn a_une_seat_is_refused_on_a_plain_map() {
    let Some(w) = game_data_webview() else {
        return;
    };
    invoke::<OpenResult>(&w, "open_as_scenario", json!({ "path": SAMPLE }))
        .expect("open as scenario");
    let refused = invoke::<PreparePreview>(
        &w,
        "prepare_preview",
        json!({
            "choices": [{ "row": "sol", "choice": "une_seat" }],
            "options": options(0),
            "map": false,
        }),
    )
    .expect_err("a plain map has no UNE seat");
    assert_eq!(refused.kind, ErrorKind::Op);
    assert_eq!(refused.message, "Only a Paint a Galaxy map has a UNE seat.");
}

#[test]
fn the_preview_maps_what_apply_writes() {
    let Some(w) = game_data_webview() else {
        return;
    };
    invoke::<OpenResult>(
        &w,
        "open_as_scenario",
        json!({ "path": SAMPLE_45, "profile": "paint_a_galaxy" }),
    )
    .expect("open as scenario");
    let bare_shell = json!(PreparePreset::BareShell.choices(ScenarioProfile::PaintAGalaxy));
    let args = |map: bool| json!({ "choices": bare_shell, "options": options(7), "map": map });
    let unmapped: PreparePreview = invoke(&w, "prepare_preview", args(false)).expect("preview");
    let shell: PreparePreview = invoke(&w, "prepare_preview", args(true)).expect("preview");
    assert!(unmapped.map.is_none(), "no map unless asked for");
    assert_eq!(shell.profile, ScenarioProfile::PaintAGalaxy);
    assert!(!shell.new_seats.is_empty());
    assert!(!shell.new_zones.is_empty());
    assert!(!shell.kept_clear.is_empty());
    let map = shell.map.expect("a map for choices that change something");
    assert_eq!(map.systems.len(), shell.changes);

    let applied: PreparedEdit = invoke::<Option<PreparedEdit>>(
        &w,
        "prepare_apply",
        json!({ "choices": bare_shell, "options": options(7) }),
    )
    .expect("apply bare shell")
    .expect("an edit");
    assert_eq!(applied.changes, shell.changes);
    assert_eq!(map.systems, applied.edit.delta.systems);
    let special: SpecialSystems = invoke(&w, "get_special_systems", json!({})).expect("special");
    assert_eq!(map.special, special.systems);
    let owners: Option<ScenarioOwners> =
        invoke(&w, "get_scenario_owners", json!({})).expect("owners");
    assert!(owners.is_some(), "the sample's scripts own systems");
    assert_eq!(map.owners, owners);
    let bypasses: Option<ScenarioBypasses> =
        invoke(&w, "get_scenario_bypasses", json!({})).expect("bypasses");
    assert_eq!(Some(map.bypasses), bypasses);
}
