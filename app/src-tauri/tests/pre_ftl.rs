//! The pre-FTL commands end to end, through the mock runtime, on a sample save: the ages the
//! game goes through, and the ops built from the install, applied and undone. What the ops hold
//! is sgf-gamedata's to test, their refusals the core's.
use serde_json::json;
use sgf_core::entity::{EntityAddr, EntityKind};
use sgf_core::ops::{Op, PreFtlRemains};
use sgf_core::views::{EditResult, ErrorKind};

use crate::common;
use common::{SAMPLE_46, invoke, opened};

/// The civilisation of the 4.6 sample, in the Steam Age, and its homeworld.
const STEAM: u32 = 234_881_050;
const HOMEWORLD: u32 = 1170;

#[test]
fn without_game_data_no_op_is_built() {
    let w = opened(SAMPLE_46);
    for (command, args) in [
        (
            "pre_ftl_age_op",
            json!({ "country": STEAM, "age": "stone_age" }),
        ),
        ("nuke_pre_ftl_op", json!({ "country": STEAM })),
    ] {
        let refused = invoke::<Op>(&w, command, args).expect_err("no game data");
        assert_eq!(refused.kind, ErrorKind::Op, "{command}");
    }
}

#[test]
fn a_civilisation_moves_to_an_age_the_game_lists() {
    let Some((w, _)) = common::with_game_data(SAMPLE_46) else {
        return;
    };
    let ages: Vec<String> = invoke(&w, "get_pre_ftl_ages", json!({})).expect("the ages");
    assert_eq!(ages.first().map(String::as_str), Some("stone_age"));
    let last = ages.last().expect("an age");
    let op: Op = invoke(
        &w,
        "pre_ftl_age_op",
        json!({ "country": STEAM, "age": last }),
    )
    .expect("the op");
    let applied: EditResult = invoke(&w, "apply_op", json!({ "op": op })).expect("applied");
    let held = applied.delta.countries.iter().find(|c| c.id == STEAM);
    assert_eq!(held.expect("the country").preftl_age.as_ref(), Some(last));
}

#[test]
fn a_removed_civilisation_can_leave_a_tomb_world() {
    let Some((w, _)) = common::with_game_data(SAMPLE_46) else {
        return;
    };
    let op: Op = invoke(&w, "nuke_pre_ftl_op", json!({ "country": STEAM })).expect("the op");
    let Op::DeletePreFtl {
        leave: PreFtlRemains::TombWorld(world),
        ..
    } = &op
    else {
        panic!("{op:?}");
    };
    assert!(world.class.is_some());
    let applied: EditResult = invoke(&w, "apply_op", json!({ "op": op })).expect("applied");
    assert_eq!(applied.delta.removed_countries, [STEAM]);
    assert!(
        applied
            .touched_entities
            .contains(&EntityAddr::new(EntityKind::Planet, HOMEWORLD))
    );
    let undone: Option<EditResult> = invoke(&w, "undo", json!({})).expect("undone");
    let back = undone.expect("an edit").delta.countries;
    assert!(back.iter().any(|c| c.id == STEAM));
}
