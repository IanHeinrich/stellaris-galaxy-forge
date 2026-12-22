//! A save system handed to another empire, end to end on the 4.5 sample: the op
//! the app applies and its undo.
use serde_json::json;
use sgf_core::ops::Op;
use sgf_core::views::EditResult;

use crate::common::{SAMPLE_45, invoke, opened};

/// Fallen empire 11 holds system 174 and keeps other colonies. Country 0 is the player's.
#[test]
fn a_system_is_handed_over_and_back() {
    let w = opened(SAMPLE_45);
    let op = Op::SetSystemOwner {
        system: 174,
        country: Some(0),
    };
    let owners = |edit: &EditResult| -> Vec<(u32, Option<u32>)> {
        let systems = edit.delta.systems.iter();
        systems.map(|s| (s.id, s.owner)).collect()
    };

    let applied: EditResult = invoke(&w, "apply_op", json!({ "op": op })).expect("apply");
    assert!(applied.dirty && applied.history.undo.len() == 1);
    assert_eq!(owners(&applied), [(174, Some(0))]);
    assert!(applied.details_stale.contains(&174));
    let countries: Vec<u32> = applied.delta.countries.iter().map(|c| c.id).collect();
    assert_eq!(countries, [0, 11]);

    let again: Result<EditResult, _> = invoke(&w, "apply_op", json!({ "op": op }));
    assert!(again.is_err(), "country 0 has it already");

    let undone: EditResult = invoke(&w, "undo", json!({})).expect("undo");
    assert_eq!(owners(&undone), [(174, Some(11))]);
}
