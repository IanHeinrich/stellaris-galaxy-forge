//! The systems the "Add a system" window shows before they are added, end to end on the 4.5 sample.
use serde_json::json;
use sgf_core::views::EditResult;

use crate::common;
use common::{SAMPLE_45, invoke, with_game_data};

#[test]
fn a_system_is_added_as_it_was_shown_with_the_lanes_asked_for() {
    let Some((w, opened)) = with_game_data(SAMPLE_45) else {
        return;
    };
    let (x, y) = (opened.galaxy.galaxy_radius + 40.0, 0.0);
    let star = json!({ "kind": "class", "star_class": "sc_g" });
    let ask = |links: serde_json::Value| json!({ "seed": 7, "x": x, "y": y, "pick": star, "links": links });
    let shown: serde_json::Value = invoke(
        &w,
        "show_new_systems",
        json!({
            "seed": 7, "x": x, "y": y, "extras": true,
            "placing": { "kind": "system", "pick": star },
        }),
    )
    .expect("show the system");
    assert_eq!(shown.as_array().map(Vec::len), Some(1));

    let refused = invoke::<EditResult>(&w, "add_random_system", ask(json!([4_000_000])));
    assert!(refused.is_err(), "no such system to join");

    let near = opened.galaxy.systems[0].id;
    let result: EditResult =
        invoke(&w, "add_random_system", ask(json!([near]))).expect("add the system");
    let system = (result.delta.systems.iter())
        .find(|s| s.added)
        .expect("the delta carries the added system");
    let details: Vec<serde_json::Value> =
        invoke(&w, "get_system_details", json!({ "ids": [system.id] })).expect("its details");
    assert_eq!(shown[0]["details"], details[0]);
    assert_eq!(shown[0]["node"]["star_class"], json!(system.star_class));
    assert_eq!(shown[0]["node"]["name"], json!(system.name));
    let to: Vec<u32> = system.lanes.iter().map(|lane| lane.to).collect();
    assert_eq!(to, [near]);
}
