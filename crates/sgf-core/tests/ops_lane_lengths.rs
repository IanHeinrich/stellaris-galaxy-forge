//! Lane lengths normalised to the floor of the distance on the real sample save, with lanes
//! listed twice and lanes whose ends disagree.

use sgf_core::ops::{Op, OpError};

use crate::common;
use crate::ops_lanes::only_once;
use common::diff::{report, snapshot};
use common::{current, open, reprojected};

#[test]
fn normalising_a_lane_writes_the_floor_of_the_distance() {
    snapshot(
        "normalise_lane_length_788_760",
        open(),
        Op::NormaliseLaneLength { a: 788, b: 760 },
    );
}

#[test]
fn normalise_lane_length_is_refused_where_there_is_nothing_to_do() {
    let mut session = open();
    assert!(!session.graph().lane(0, 752).unwrap().stale);
    assert!(matches!(
        session.apply(Op::NormaliseLaneLength { a: 0, b: 752 }),
        Err(OpError::AlreadyNormal)
    ));
    assert_eq!(
        session
            .apply(Op::NormaliseLaneLength { a: 0, b: 1 })
            .unwrap_err()
            .message(),
        "There's no lane between Gamma Refuge #0 and Grugmora #1."
    );
    assert_eq!(
        session
            .apply(Op::NormaliseLaneLength { a: 0, b: 0 })
            .unwrap_err()
            .message(),
        "Can't run a lane from Gamma Refuge #0 to itself."
    );
    assert!(!session.is_dirty());
}

#[test]
fn normalising_after_a_move_rewrites_only_the_decimal_lengths() {
    // A move keeps each entry's form, so an integer length is already floor(distance).
    let mut session = open();
    session
        .apply(Op::MoveSystem {
            system: 0,
            x: -150.0,
            y: 60.0,
        })
        .unwrap();
    let moved = current(&session);
    assert!(matches!(
        session.apply(Op::NormaliseLaneLengths { systems: vec![0] }),
        Err(OpError::AlreadyNormal)
    ));
    assert_eq!(current(&session), moved);

    // 786's lanes were written by an event as exact decimals, which the move preserves.
    let mut session = open();
    session
        .apply(Op::MoveSystem {
            system: 786,
            x: -60.0,
            y: -190.0,
        })
        .unwrap();
    let moved = current(&session);
    assert!(session.graph().systems[&786].lanes.iter().all(|l| l.stale));
    let result = session
        .apply(Op::NormaliseLaneLengths { systems: vec![786] })
        .unwrap();
    assert!(session.graph().systems[&786].lanes.iter().all(|l| !l.stale));
    assert_eq!(session.graph().systems, reprojected(&session).systems);
    common::snapshot(
        "normalise_lane_lengths_after_move",
        &report(&session, &result),
    );

    session.undo().expect("undo").expect("an op to undo");
    assert_eq!(current(&session), moved);
    assert!(session.graph().systems[&786].lanes.iter().all(|l| l.stale));
}

/// The game lists 154-708 twice on both ends, and normalising the lane writes every entry.
#[test]
fn a_lane_listed_twice_is_normalised_on_every_entry() {
    let mut session = common::open_edited(|gamestate| {
        for (a, b) in [(154, 708), (708, 154)] {
            let table = gamestate
                .find("\ngalactic_object=\n{")
                .expect("the systems");
            let start = table + gamestate[table..].find(&format!("\n\t{a}=\n")).expect("it");
            let end = start + gamestate[start..].find("\n\t}\n").expect("its end");
            let entry = |length: u32| format!("\t\t\t\tto={b}\n\t\t\t\tlength={length}\n");
            let system = &gamestate[start..end];
            assert_eq!(system.matches(&entry(22)).count(), 2, "{a} lists {b}");
            let longer = system.replace(&entry(22), &entry(99));
            gamestate.replace_range(start..end, &longer);
        }
    });
    assert!(session.graph().lane(154, 708).unwrap().stale);

    session
        .apply(Op::NormaliseLaneLengths { systems: vec![154] })
        .expect("normalise");
    let floor = (session.graph().systems[&154].x - session.graph().systems[&708].x)
        .hypot(session.graph().systems[&154].y - session.graph().systems[&708].y)
        .floor();
    for (a, b) in [(154, 708), (708, 154)] {
        let lengths: Vec<f64> = (session.graph().systems[&a].lanes.iter())
            .filter(|lane| lane.to == b)
            .map(|lane| lane.length)
            .collect();
        assert_eq!(lengths, [floor, floor], "{a} lists {b}");
    }
    session.undo().expect("undo").expect("an op to undo");
    assert_eq!(current(&session), session.doc().original());
}

/// A lane whose two ends hold different lengths is left as it is.
#[test]
fn a_lane_whose_ends_disagree_is_not_normalised() {
    // System 0 lists 752 at 40 where 752 lists 0 at 33.
    let mut session = common::open_edited(|gamestate| {
        *gamestate = only_once(
            gamestate,
            "\t\t\t\tto=752\n\t\t\t\tlength=33",
            "\t\t\t\tto=752\n\t\t\t\tlength=40",
        );
    });
    assert_eq!(session.graph().lane(0, 752).map(|l| l.length), Some(40.0));
    assert_eq!(session.graph().lane(752, 0).map(|l| l.length), Some(33.0));
    assert_eq!(
        session
            .apply(Op::NormaliseLaneLength { a: 0, b: 752 })
            .unwrap_err()
            .message(),
        "The lane between Gamma Refuge #0 and Mira #752 has a different length at each end."
    );
    // The plural leaves the lane as it is and normalises the rest of system 0's.
    let normalised = session.apply(Op::NormaliseLaneLengths { systems: vec![0] });
    assert_eq!(session.graph().lane(0, 752).map(|l| l.length), Some(40.0));
    assert_eq!(session.graph().lane(752, 0).map(|l| l.length), Some(33.0));
    if normalised.is_ok() {
        session.undo().expect("undo");
    }
    assert_eq!(current(&session), session.doc().original());
}
