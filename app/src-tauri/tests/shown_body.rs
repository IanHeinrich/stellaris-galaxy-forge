//! The planet the window that adds one shows before it is added, end to end on the 4.5 sample.
use serde_json::{Value, json};
use sgf_app_lib::views::Added;
use sgf_core::views::ErrorKind;

use crate::common;
use common::{SAMPLE_45, SCENARIO, invoke, opened, with_game_data};

fn desert() -> Value {
    json!({
        "system": 408, "parent": null, "class": "pc_desert", "size": 17,
        "radius": 170.0, "angle": 200.0, "seed": 7,
        "look": { "model": null, "landscape": "pc_gaia", "ring": true },
    })
}

#[test]
fn a_planet_is_added_as_it_was_shown() {
    let Some((w, _)) = with_game_data(SAMPLE_45) else {
        return;
    };
    let shown: Value = invoke(&w, "show_new_body", desert()).expect("show the planet");
    let added: Added = invoke(&w, "add_body", desert()).expect("add the planet");
    assert_eq!(shown["body"], json!(added.planets[0]));
    assert_eq!(added.edit.history.undo.len(), 1, "showing left no step");
    let details: Vec<Value> =
        invoke(&w, "get_system_details", json!({ "ids": [408] })).expect("its details");
    assert_eq!(shown["system"]["details"], details[0]);
}

#[test]
fn a_document_that_takes_no_planets_shows_none() {
    let w = opened(SCENARIO);
    let refused = invoke::<Value>(&w, "show_new_body", desert()).expect_err("refused");
    assert_eq!(refused.kind, ErrorKind::Op);
    assert_eq!(refused.message, "Planets can't be added to this document.");
}
