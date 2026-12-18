//! Deleting a save planet and removing a colony, end to end on the 4.5 sample: the dry run
//! the menus ask for, and the op the app applies.
use serde_json::json;
use sgf_core::message::Message;
use sgf_core::ops::Op;
use sgf_core::views::{EditResult, ErrorKind};

use crate::common::{SAMPLE_45, SAMPLE_46, invoke, kind, opened};

/// Gas giant 99 of system 140 has two bare moons; 0 is a star; colony 18 on planet 517 is
/// a fallen empire's; 2445 is a ring world segment. The dry run answers the core's refusal
/// as it stands, or nothing when the op would apply.
#[test]
fn deletes_are_checked_and_applied() {
    let w = opened(SAMPLE_45);
    let check = |op: Op| -> Option<String> {
        let refused: Option<Message> =
            invoke(&w, "check_op", json!({ "op": op })).expect("dry run");
        refused.map(|message| message.to_string())
    };
    assert_eq!(check(Op::DeleteBody { body: 99 }), None);
    assert_eq!(check(Op::RemoveColony { body: 517 }), None);
    for refused in [0, 2445] {
        let reason = check(Op::DeleteBody { body: refused });
        assert!(
            reason.is_some_and(|r| !r.is_empty()),
            "planet {refused} is refused with a reason"
        );
    }

    let applied: EditResult =
        invoke(&w, "apply_op", json!({ "op": Op::DeleteBody { body: 99 } })).expect("apply");
    assert!(applied.dirty);
    assert_eq!(applied.history.undo.len(), 1);
    assert_eq!(applied.details_stale, [140]);
    assert!(
        check(Op::DeleteBody { body: 99 }).is_some(),
        "the planet is gone, so a second delete is refused"
    );
}

/// The inverse a delete records writes whole entities, so the app may not send it, and a
/// batch cannot be dry-run.
#[test]
fn a_restore_and_a_batch_are_refused() {
    let w = opened(SAMPLE_45);
    let restore = Op::RestoreEntities {
        description: Message::new("ops.restored").arg("what", "planet #23"),
        entities: Vec::new(),
    };
    let applied: Result<EditResult, _> = invoke(&w, "apply_op", json!({ "op": restore }));
    assert_eq!(kind(applied), ErrorKind::Op);
    let batch = Op::Batch {
        description: Message::new("ops.restored").arg("what", "planet #23"),
        ops: vec![restore.clone()],
    };
    let applied: Result<EditResult, _> = invoke(&w, "apply_op", json!({ "op": batch }));
    assert_eq!(kind(applied), ErrorKind::Op);
    let checked: Result<Option<Message>, _> = invoke(&w, "check_op", json!({ "op": restore }));
    assert_eq!(kind(checked), ErrorKind::Op);

    let batch = Op::Batch {
        description: Message::new("ops.deleted").arg("what", "two planets"),
        ops: vec![Op::DeleteBody { body: 23 }, Op::DeleteBody { body: 99 }],
    };
    let checked: Option<Message> = invoke(&w, "check_op", json!({ "op": batch })).expect("check");
    assert!(
        checked.is_some(),
        "a batch is answered with a reason, not checked op by op"
    );
}

/// The delete-system confirmation asks the core what goes with the system: system 12 is
/// described as a deletion, and 459, a capital and an empire's starting system, comes back as
/// the refusal. The session is left as it was.
#[test]
fn a_system_delete_is_described_or_refused() {
    let w = opened(SAMPLE_46);
    let described: Message = invoke(
        &w,
        "describe_op",
        json!({ "op": Op::DeleteSystem { system: 12 } }),
    )
    .expect("system 12 can be deleted");
    let described = described.to_string();
    assert!(described.starts_with("Deleted "), "{described}");

    let refused: Result<Message, _> = invoke(
        &w,
        "describe_op",
        json!({ "op": Op::DeleteSystem { system: 459 } }),
    );
    let error = refused.expect_err("system 459 is a capital");
    assert_eq!(error.kind, ErrorKind::Op);
    assert!(!error.message.to_string().is_empty());

    let still: Option<Message> = invoke(
        &w,
        "check_op",
        json!({ "op": Op::DeleteSystem { system: 12 } }),
    )
    .expect("check");
    assert_eq!(still, None, "describing applied nothing");
}
