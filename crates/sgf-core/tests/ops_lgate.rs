//! The L-Gate outcome op on both sample saves: the diff each switch produces is
//! snapshotted, a reload of the edited bytes reads the new outcome, and undo puts the
//! original bytes back.

use sgf_core::ops::Op;
use sgf_core::projections::galaxy::{LGate, LGateOutcome};
use sgf_core::session::{OpResult, Session};

use crate::common;
use common::diff::{plain_report, snapshot_step};
use common::{current, open, open_4_5, open_edited, reprojected};

fn set(outcome: LGateOutcome) -> Op {
    Op::SetLGateOutcome { outcome }
}

fn unopened(outcome: LGateOutcome) -> Option<LGate> {
    Some(LGate {
        outcome,
        opened: false,
    })
}

/// Round-trip and snapshot `outcome` on `session`, and check the projection, a reload of
/// the bytes and the app's delta read it.
fn switch(session: &mut Session, outcome: LGateOutcome, snapshot: &str) -> OpResult {
    let result = snapshot_step(session, snapshot, set(outcome));
    assert_read(session, outcome, snapshot, &result);
    result
}

/// The projection, a reload of the bytes and the app's delta read `outcome`.
fn assert_read(session: &Session, outcome: LGateOutcome, snapshot: &str, result: &OpResult) {
    assert_eq!(session.graph().lgate, unopened(outcome), "{snapshot}");
    assert_eq!(reprojected(session).lgate, unopened(outcome), "{snapshot}");
    let edit = session.edit_result(result.clone());
    assert_eq!(
        edit.delta.lgate,
        unopened(outcome),
        "{snapshot}: reaches the app"
    );
}

#[test]
fn the_4_5_samples_gray_tempest_switches_to_each_other_outcome_and_back() {
    assert_eq!(
        open_4_5().graph().lgate,
        unopened(LGateOutcome::GrayTempest)
    );
    for (outcome, snapshot) in [
        (LGateOutcome::LDrakes, "gray_tempest_to_l_drakes"),
        (
            LGateOutcome::DessanuConsonance,
            "gray_tempest_to_dessanu_consonance",
        ),
        (LGateOutcome::Empty, "gray_tempest_to_empty"),
    ] {
        let mut session = open_4_5();
        let result = switch(&mut session, outcome, snapshot);
        if outcome == LGateOutcome::LDrakes {
            assert_eq!(
                result.entry.description.to_string(),
                "Set the L-Gate outcome to L-Drakes"
            );
        }
        session.apply(set(LGateOutcome::GrayTempest)).unwrap();
        assert_eq!(current(&session), session.doc().original());
        assert_eq!(session.graph().lgate, unopened(LGateOutcome::GrayTempest));
    }
}

#[test]
fn the_4_4_samples_empty_cluster_takes_l_drakes() {
    let mut session = open();
    let result = session.apply(set(LGateOutcome::LDrakes)).expect("apply");
    common::snapshot("empty_to_l_drakes", &plain_report(&session, &result));
    assert_read(
        &session,
        LGateOutcome::LDrakes,
        "empty_to_l_drakes",
        &result,
    );
}

#[test]
fn the_outcome_is_refused_once_a_gate_has_opened_or_where_there_is_none_to_set() {
    let flag = "\tgame_started=62808000\n";
    let mut opened = open_edited(|gamestate| {
        *gamestate = gamestate.replacen(flag, &format!("{flag}\tl_cluster_opened=62900000\n"), 1);
    });
    assert_eq!(
        opened
            .apply(set(LGateOutcome::LDrakes))
            .unwrap_err()
            .message(),
        "Can't change the L-Gate outcome, because a gate has opened and the outcome has already spawned."
    );

    let mut no_gate = open_edited(|gamestate| {
        *gamestate = gamestate.replace("type=\"lgate\"", "type=\"sgf_test\"");
    });
    assert_eq!(no_gate.graph().lgate, None);
    assert_eq!(
        no_gate
            .apply(set(LGateOutcome::LDrakes))
            .unwrap_err()
            .message(),
        "The galaxy has no L-Gate."
    );

    let mut unchanged = open();
    let error = unchanged.apply(set(LGateOutcome::Empty)).unwrap_err();
    assert_eq!(
        error.to_string(),
        "The L-Gate outcome is already Empty cluster."
    );

    for session in [&opened, &no_gate, &unchanged] {
        assert!(!session.doc().is_dirty());
    }
}
