//! Deleting a save megastructure through its command on the 4.5 sample: what the install's
//! game data adds to the delete.
use serde_json::json;
use sgf_core::views::EditResult;

use crate::common::{SAMPLE_45, invoke, opened, with_game_data};

/// The Shroud Seal, row 2 of system 14, leaves its modifier on the system. With the install's
/// game data the command takes it back with the row; without, the row goes alone.
#[test]
fn the_command_takes_back_what_the_install_says() {
    let w = opened(SAMPLE_45);
    let alone: EditResult = invoke(&w, "delete_megastructure", json!({ "megastructure": 2 }))
        .expect("delete without game data");
    assert_eq!(
        alone.entry.description.to_string(),
        "Deleted megastructure #2 (shroud_seal) in Mareenius #14"
    );

    let Some((w, _)) = with_game_data(SAMPLE_45) else {
        return;
    };
    let taken: EditResult = invoke(&w, "delete_megastructure", json!({ "megastructure": 2 }))
        .expect("delete with game data");
    assert_eq!(
        taken.entry.description.to_string(),
        "Deleted megastructure #2 (Shroud Seal) in Mareenius #14, and took back 1 modifier"
    );
    assert_eq!(taken.details_stale, [14]);
}

/// A Science Nexus and a restored complex's orbital share gas giant 6 of Alari (169). The shell
/// fills in what each type leaves, so the Nexus moves off the shared planet, which an op sent
/// without the marks may not, and the delete command fills them in too.
#[test]
fn the_shell_reads_what_each_type_on_a_shared_planet_leaves() {
    let Some((w, _)) = with_game_data(SAMPLE_45) else {
        return;
    };
    let nexus = json!({
        "system": 169, "kind": "think_tank_3", "place": { "place": "body", "body": 6 },
        "keepPlanet": false, "moons": "keep"
    });
    invoke::<serde_json::Value>(&w, "add_megastructure", nexus).expect("the Science Nexus");
    let habitat = json!({ "system": 169, "body": 6, "kind": "habitat_central_complex_restored" });
    invoke::<serde_json::Value>(&w, "add_habitat", habitat).expect("the habitat and its orbital");
    let moved = json!({
        "op": { "type": "MoveMegastructure", "megastructure": 16, "at": { "place": "body", "body": 4 } }
    });
    invoke::<EditResult>(&w, "apply_op", moved.clone()).expect("off the shared planet");
    invoke::<EditResult>(&w, "undo", json!({})).expect("undo");
    let deleted: EditResult =
        invoke(&w, "delete_megastructure", json!({ "megastructure": 17 })).expect("the orbital");
    assert!(
        deleted
            .entry
            .description
            .to_string()
            .contains("(Major Orbital)")
    );
    invoke::<EditResult>(&w, "apply_op", moved).expect("off its planet, alone now");
}

/// The ruined Dyson Sphere, row 3 of system 25, may change to the stages its chain links to,
/// and the shell fills in what each type leaves when the change is sent bare. Without game
/// data it lists none.
#[test]
fn a_megastructure_changes_to_a_type_its_chain_links_to() {
    let w = opened(SAMPLE_45);
    let none: Vec<String> = invoke(
        &w,
        "get_megastructure_type_choices",
        json!({ "megastructure": 3 }),
    )
    .expect("types without game data");
    assert!(none.is_empty(), "{none:?}");

    let Some((w, _)) = with_game_data(SAMPLE_45) else {
        return;
    };
    let types: Vec<String> = invoke(
        &w,
        "get_megastructure_type_choices",
        json!({ "megastructure": 3 }),
    )
    .expect("types with game data");
    assert_eq!(
        types.first().map(String::as_str),
        Some("dyson_sphere_ruined")
    );
    let other = types.get(1).expect("a linked type").clone();
    let changed: EditResult = invoke(
        &w,
        "apply_op",
        json!({ "op": { "type": "SetMegastructureType", "megastructure": 3, "kind": other } }),
    )
    .expect("the change");
    assert!(
        changed
            .entry
            .description
            .to_string()
            .contains("#3 (Ruined Dyson Sphere) in Gossok #25 to "),
        "{}",
        changed.entry.description
    );
}
