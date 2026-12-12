//! The precursor commands end to end, through the mock runtime, on the real sample saves:
//! every human empire listed, and the ops built from the install, applied, read back and
//! undone. How an empire is judged is sgf-gamedata's to test, the ops' refusals the core's.
use serde_json::{Value, json};
use sgf_app_lib::views::EmpirePrecursors;
use sgf_core::document::Document;
use sgf_core::ops::Op;
use sgf_core::views::{EditResult, ErrorKind};
use sgf_gamedata::empire_precursor::{HeldPrecursor, PrecursorRefusal};

use crate::common;
use common::{SAMPLE_46, SCENARIO, hand_written, invoke, opened};

fn precursors(w: &tauri::WebviewWindow<tauri::test::MockRuntime>) -> EmpirePrecursors {
    invoke(w, "get_empire_precursors", json!({})).expect("empire precursors")
}

#[test]
fn without_game_data_the_player_is_listed_unread_and_no_op_is_built() {
    let w = opened(SAMPLE_46);
    let read = precursors(&w);
    assert_eq!(read.empires.len(), 1, "{read:?}");
    assert_eq!(read.empires[0].held, HeldPrecursor::Unread);
    assert!(read.offers.is_empty());
    let refused = invoke::<Op>(
        &w,
        "add_precursor_op",
        json!({ "country": read.empires[0].country, "precursor": "precursor_1" }),
    )
    .expect_err("no game data");
    assert_eq!(refused.kind, ErrorKind::Op);
}

#[test]
fn a_scenario_has_no_human_empire() {
    let w = opened(SCENARIO);
    assert!(precursors(&w).empires.is_empty());
}

#[test]
fn every_player_of_a_multiplayer_save_is_listed() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let sample = Document::load(SAMPLE_46).expect("the 4.6 sample");
    let mut gamestate = String::from_utf8(sample.original().to_vec()).expect("utf-8");
    let first = "\t\tcountry=0\n\t}\n";
    let at = gamestate.find(first).expect("the player entry") + first.len();
    gamestate.insert_str(at, "\t{\n\t\tname=\"Kel\"\n\t\tcountry=1\n\t}\n");
    let path = dir.path().join("multiplayer.sav");
    Document::from_bytes(gamestate.into_bytes(), sample.meta().to_vec())
        .expect("index the edit")
        .save_as(&path)
        .expect("write the edit");
    let w = opened(&path);
    let countries: Vec<u32> = precursors(&w).empires.iter().map(|e| e.country).collect();
    assert_eq!(countries, [0, 1]);
}

#[test]
fn a_precursor_is_given_read_back_and_undone() {
    let Some((w, _)) = common::with_game_data(SAMPLE_46) else {
        return;
    };
    let read = precursors(&w);
    let country = read.empires[0].country;
    assert_eq!(read.empires[0].held, HeldPrecursor::None);
    let vultaum = read
        .offers
        .iter()
        .find(|offer| offer.key == "precursor_1")
        .expect("the install defines Vultaum");
    assert_eq!(vultaum.refused, None);
    for four in [
        "precursor_baol_1",
        "precursor_zroni_1",
        "precursor_inetian",
        "precursor_adakkaria",
    ] {
        let offer = read.offers.iter().find(|offer| offer.key == four);
        assert_eq!(offer.map(|offer| offer.refused), Some(None), "{four}");
    }

    let add: Op = invoke(
        &w,
        "add_precursor_op",
        json!({ "country": country, "precursor": "precursor_1" }),
    )
    .expect("an add");
    let applied: EditResult = invoke(&w, "apply_op", json!({ "op": add })).expect("applied");
    assert!(
        applied.touched_entities.iter().any(|addr| {
            serde_json::to_value(addr).unwrap() == json!({ "kind": "country", "id": country })
        }),
        "{:?}",
        applied.touched_entities
    );
    let given = HeldPrecursor::Given {
        precursor: "precursor_1".to_owned(),
    };
    assert_eq!(precursors(&w).empires[0].held, given);

    let remove: Op = invoke(
        &w,
        "remove_precursor_op",
        json!({ "country": country, "precursor": "precursor_1" }),
    )
    .expect("a removal");
    invoke::<EditResult>(&w, "apply_op", json!({ "op": remove })).expect("removed");
    assert_eq!(precursors(&w).empires[0].held, HeldPrecursor::None);
    invoke::<Value>(&w, "undo", json!({})).expect("undo the removal");
    assert_eq!(precursors(&w).empires[0].held, given);
    invoke::<Value>(&w, "undo", json!({})).expect("undo the add");
    assert_eq!(precursors(&w).empires[0].held, HeldPrecursor::None);
}

/// An install of one precursor whose intro does what the ops cannot write.
const UNWRITABLE: [(&str, &str); 3] = [
    (
        "common/precursor_civilizations/fx.txt",
        "precursor_fx = {\n}\n",
    ),
    (
        "common/on_actions/fx.txt",
        "on_survey_planet = {\n\trandom_events = {\n\t\t6 = fx.1\n\t}\n}\n",
    ),
    (
        "events/fx.txt",
        "namespace = fx\nship_event = {\n\tid = fx.1\n\tis_triggered_only = yes\n\ttrigger = { solar_system = { has_star_flag = precursor_fx } }\n\timmediate = { owner = { add_modifier = { modifier = fx } } }\n}\n",
    ),
];

#[test]
fn an_intro_the_ops_cannot_write_is_offered_as_unwritable() {
    let dir = tempfile::tempdir().expect("tempdir");
    let install = hand_written(dir.path(), &UNWRITABLE);
    let w = opened(SAMPLE_46);
    invoke::<Value>(
        &w,
        "load_game_data",
        json!({ "installPath": install, "mods": false }),
    )
    .unwrap_or_else(|e| panic!("load game data: {}", e.message));
    let read = precursors(&w);
    let refused: Vec<_> = read
        .offers
        .iter()
        .map(|offer| (offer.key.as_str(), offer.refused))
        .collect();
    assert_eq!(
        refused,
        [("precursor_fx", Some(PrecursorRefusal::Unwritable))]
    );
}
