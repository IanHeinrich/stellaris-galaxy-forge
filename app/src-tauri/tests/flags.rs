//! The flag catalogue commands and the flag ops end to end, through the mock runtime, on the
//! real sample saves. What the catalogue holds is the gamedata crate's to test.
use serde_json::{Value, json};
use sgf_core::views::EditResult;
use sgf_core::views::details::SystemDetails;
use sgf_gamedata::flag_catalogue::view::{FlagGroupCount, FlagRow, FlagView};

use crate::common;
use common::{SAMPLE, SAMPLE_45, invoke, opened};

#[test]
fn the_flag_catalogue_answers_empty_without_game_data() {
    let w = opened(SAMPLE);
    let groups: Vec<FlagGroupCount> =
        invoke(&w, "get_flag_groups", json!({ "level": "system" })).expect("groups");
    assert!(groups.is_empty(), "{groups:?}");
    let rows: Vec<FlagRow> = invoke(
        &w,
        "get_flags_in",
        json!({ "level": "system", "group": { "kind": "precursor_regions" } }),
    )
    .expect("rows in a group");
    assert!(rows.is_empty(), "{rows:?}");
    let found: Vec<FlagRow> = invoke(
        &w,
        "search_flags",
        json!({ "level": "global", "text": "game" }),
    )
    .expect("search");
    assert!(found.is_empty(), "{found:?}");
    let flag: Option<FlagView> = invoke(
        &w,
        "get_flag",
        json!({ "level": "system", "name": "precursor_1" }),
    )
    .expect("one flag");
    assert_eq!(flag, None);
}

#[test]
fn the_flag_catalogue_answers_with_the_install() {
    let Some((w, _)) = common::with_game_data(SAMPLE) else {
        return;
    };
    let groups: Vec<FlagGroupCount> =
        invoke(&w, "get_flag_groups", json!({ "level": "system" })).expect("groups");
    let regions = groups
        .iter()
        .find(|g| serde_json::to_value(&g.group).unwrap() == json!({ "kind": "precursor_regions" }))
        .expect("a system has precursor regions");
    assert!(regions.count > 0);

    let rows: Vec<FlagRow> = invoke(
        &w,
        "get_flags_in",
        json!({ "level": "system", "group": { "kind": "precursor_regions" } }),
    )
    .expect("rows in a group");
    assert_eq!(rows.len(), regions.count as usize);
    assert!(rows.iter().any(|r| r.name == "precursor_1"), "{rows:?}");

    let found: Vec<FlagRow> = invoke(
        &w,
        "search_flags",
        json!({ "level": "global", "text": "GAME_STARTED" }),
    )
    .expect("search");
    assert!(found.iter().any(|r| r.name == "game_started"), "{found:?}");

    let flag: Option<FlagView> = invoke(
        &w,
        "get_flag",
        json!({ "level": "system", "name": "precursor_1" }),
    )
    .expect("one flag");
    let flag = flag.expect("precursor_1 is in the catalogue");
    assert_ne!(
        flag.label, "precursor_1",
        "a region flag takes its precursor's name"
    );
    let unknown: Option<FlagView> = invoke(
        &w,
        "get_flag",
        json!({ "level": "country", "name": "no_such_flag_anywhere" }),
    )
    .expect("an unknown flag");
    assert_eq!(unknown, None);
}

/// The names in a delta's flag list, as the app reads them.
fn names(flags: &Value) -> Vec<String> {
    flags
        .as_array()
        .expect("a flag list")
        .iter()
        .map(|f| f["name"].as_str().expect("a name").to_owned())
        .collect()
}

#[test]
fn a_flag_edit_sends_the_holders_flags_back_with_their_values() {
    let w = opened(SAMPLE_45);
    let added: EditResult = invoke(
        &w,
        "apply_op",
        json!({ "op": { "type": "AddFlag", "holder": { "kind": "galaxy" }, "name": "sgf_probe" } }),
    )
    .expect("a global flag is added");
    let delta = serde_json::to_value(&added.delta).unwrap();
    assert!(names(&delta["global_flags"]).contains(&"sgf_probe".to_owned()));
    let probe = delta["global_flags"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["name"] == "sgf_probe")
        .unwrap();
    assert_eq!(probe["value"]["kind"], "plain", "{probe}");

    let undone: Option<EditResult> = invoke(&w, "undo", json!({})).expect("undo");
    let delta = serde_json::to_value(undone.expect("an undo").delta).unwrap();
    assert!(!names(&delta["global_flags"]).contains(&"sgf_probe".to_owned()));

    let country: EditResult = invoke(
        &w,
        "apply_op",
        json!({ "op": { "type": "AddFlag", "holder": { "kind": "country", "country": 0 }, "name": "sgf_probe" } }),
    )
    .expect("a country flag is added");
    let countries = serde_json::to_value(&country.delta.countries).unwrap();
    let held = countries
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == 0)
        .expect("country 0 comes back");
    assert!(names(&held["flags"]).contains(&"sgf_probe".to_owned()));
}

#[test]
fn a_body_flag_edit_stales_its_systems_details_which_then_list_it() {
    let w = opened(SAMPLE_45);
    let details: Vec<SystemDetails> =
        invoke(&w, "get_system_details", json!({ "ids": [0] })).expect("details");
    let body = details[0].planets.first().expect("system 0 has a body").id;
    let added: EditResult = invoke(
        &w,
        "apply_op",
        json!({ "op": { "type": "AddFlag", "holder": { "kind": "body", "body": body }, "name": "sgf_probe" } }),
    )
    .expect("a body flag is added");
    assert_eq!(added.details_stale, [0]);
    let details: Vec<SystemDetails> =
        invoke(&w, "get_system_details", json!({ "ids": [0] })).expect("details");
    let planet = details[0].planets.iter().find(|p| p.id == body).unwrap();
    let flags = planet.flags.as_ref().expect("a save body's flags are read");
    assert!(flags.iter().any(|f| f.name == "sgf_probe"), "{flags:?}");
}

#[test]
fn a_system_flag_edit_sends_the_systems_back_with_their_flags() {
    let w = opened(SAMPLE_45);
    let op = |kind: &str| {
        let ops: Vec<Value> = [0, 1]
            .map(|system| {
                json!({ "type": kind, "holder": { "kind": "system", "system": system }, "name": "sgf_probe" })
            })
            .into();
        json!({ "op": { "type": "Batch", "description": { "key": "ops.added", "args": { "what": "a probe" } }, "ops": ops } })
    };
    let has_probe = |result: &EditResult, system: u32| {
        let systems = serde_json::to_value(&result.delta.systems).unwrap();
        let node = systems
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == system)
            .unwrap_or_else(|| panic!("system {system} comes back"));
        names(&node["flags"]).contains(&"sgf_probe".to_owned())
    };
    let added: EditResult = invoke(&w, "apply_op", op("AddFlag")).expect("system flags are added");
    assert!(has_probe(&added, 0) && has_probe(&added, 1));
    let removed: EditResult =
        invoke(&w, "apply_op", op("RemoveFlag")).expect("system flags are removed");
    assert!(!has_probe(&removed, 0) && !has_probe(&removed, 1));
}
