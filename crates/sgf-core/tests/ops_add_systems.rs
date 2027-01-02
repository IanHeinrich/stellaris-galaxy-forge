//! A shape's systems added to a save as one batch: the ids they take, the lanes between
//! them and to a held system, one undo step, and what the builder refuses before any op
//! is applied.

use sgf_core::message::Message;
use sgf_core::ops::{BULK_ADD_CAP, LaneEnd, Op, OpError, SystemAdd, SystemSpec};
use sgf_core::session::Session;

use crate::common;
use common::diff::{consistent_step, report, snapshot_step};
use common::spec::{SAMPLE_4_5, mura, small};
use common::{current, holds, open_4_5};

const DESCRIPTION: &str = "Added 3 systems in a ring";

fn description() -> Message {
    Message::new("ops.added").arg("what", "3 systems in a ring")
}

fn adds(specs: Vec<SystemSpec>) -> Vec<SystemAdd> {
    specs.into_iter().map(SystemAdd::from).collect()
}

fn specs(points: &[(f64, f64)]) -> Vec<SystemSpec> {
    points
        .iter()
        .enumerate()
        .map(|(i, &at)| small(&format!("Sgf_Shape_{i}"), at, Vec::new()))
        .collect()
}

/// Three systems at the spike's place and the two beside it.
fn three() -> Vec<SystemSpec> {
    let spike = mura();
    let [a, b] = SAMPLE_4_5.spots;
    specs(&[(spike.x, spike.y), a, b])
}

fn new(index: u32) -> LaneEnd {
    LaneEnd::New { index }
}

fn shape_op(session: &Session, specs: Vec<SystemSpec>, lanes: &[(LaneEnd, LaneEnd)]) -> Op {
    session
        .save("errors.doing.add_systems")
        .expect("a 4.5 save")
        .add_systems_op(adds(specs), lanes, true, Some(description()))
        .expect("the op")
}

fn refused(specs: Vec<SystemSpec>, lanes: &[(LaneEnd, LaneEnd)]) -> OpError {
    let session = open_4_5();
    let error = session
        .save("errors.doing.add_systems")
        .expect("a 4.5 save")
        .add_systems_op(adds(specs), lanes, true, Some(description()))
        .expect_err("refused");
    assert!(!session.doc().is_dirty(), "{error}");
    assert!(session.history().undo.is_empty(), "{error}");
    error
}

/// The three take the ids after the save's last, each marked added, joined in a ring with
/// the middle one linked to a system the save holds; one undo takes them all out byte for
/// byte and redo writes the same bytes.
#[test]
fn three_systems_in_a_ring_with_a_lane_to_a_held_system() {
    let mut session = open_4_5();
    let first = SAMPLE_4_5.id;
    let held = SAMPLE_4_5.near[0];
    let lanes = [
        (new(0), new(1)),
        (new(1), new(2)),
        (new(2), new(0)),
        (new(1), LaneEnd::Held { system: held }),
    ];
    let op = shape_op(&session, three(), &lanes);
    let result = consistent_step(&mut session, "shape", op);

    assert_eq!(result.entry.description.to_string(), DESCRIPTION);
    for id in first..first + 3 {
        assert!(session.system(id).expect("a new system").added, "{id}");
    }
    assert!(session.system(first + 3).is_none());
    let graph = session.graph();
    for (a, b) in [
        (first, first + 1),
        (first + 1, first + 2),
        (first + 2, first),
        (first + 1, held),
    ] {
        assert!(graph.lane(a, b).is_some(), "{a}-{b}");
    }
    common::snapshot("ring_and_held_lane", &report(&session, &result));
}

/// Two systems 4 units from one the save holds and 3 from each other. They go in added one
/// after the other, as the builder's op and as a batch of adds, and each way writes the same
/// bytes, undone and redone.
#[test]
fn systems_closer_than_the_game_spawns_them_go_in_every_way() {
    let mut session = open_4_5();
    let held = session.system(SAMPLE_4_5.near[0]).expect("the held system");
    let specs = specs(&[(held.x + 4.0, held.y), (held.x + 4.0, held.y + 3.0)]);
    let add = |spec: &SystemSpec| Op::AddSystemFromSpec { spec: spec.clone() };

    consistent_step(&mut session, "the first", add(&specs[0]));
    snapshot_step(&mut session, "two_systems_added_close", add(&specs[1]));
    let written = current(&session);

    let built = shape_op(&open_4_5(), specs.clone(), &[]);
    let batch = Op::Batch {
        description: description(),
        ops: specs.iter().map(add).collect(),
    };
    for (way, op) in [("the builder's op", built), ("a batch", batch)] {
        let mut session = open_4_5();
        consistent_step(&mut session, way, op);
        assert!(holds(&session, &written), "{way} writes other bytes");
    }
}

#[test]
fn what_the_builder_refuses() {
    let [a, _] = SAMPLE_4_5.spots;

    let error = refused(specs(&[a; BULK_ADD_CAP + 1]), &[]);
    assert!(
        matches!(
            error,
            OpError::TooManySystems {
                count: 201,
                cap: 200
            }
        ),
        "{error}"
    );

    let held = SAMPLE_4_5.near[0];
    let system = open_4_5().system(held).expect("the held system").clone();
    // Each point is written with five decimals, so these two are the same.
    let error = refused(specs(&[(system.x + 1e-6, system.y)]), &[]);
    assert!(
        matches!(error, OpError::SamePoint { id, .. } if id == held),
        "{error}"
    );
    assert_eq!(
        error.to_string(),
        "Can't put a system there, because Suter #420 is already at that point."
    );

    let error = refused(specs(&[a, a]), &[]);
    assert!(
        matches!(error, OpError::SamePoint { id, name: None } if id == SAMPLE_4_5.id),
        "{error}"
    );
    assert_eq!(
        error.to_string(),
        "Two of the new systems are at the same point."
    );

    let error = refused(three(), &[(new(0), new(3))]);
    assert!(
        matches!(error, OpError::UnknownSystem(id) if id == SAMPLE_4_5.id + 3),
        "{error}"
    );

    let error = refused(Vec::new(), &[]);
    assert!(matches!(error, OpError::EmptyBatch), "{error}");
}
