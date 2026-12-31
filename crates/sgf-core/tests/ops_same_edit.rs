//! One edit that a player can make in several ways: on one system or on a selection that holds
//! only it, and on its own or as a step of several edits. Each way writes the same bytes.

use sgf_core::message::Message;
use sgf_core::ops::{LanePair, NewSystem, Op, SystemMove};
use sgf_core::session::Session;

use crate::common;
use common::examples::{self, one_of_each};
use common::{current, holds};

/// The other ops that ask for just what `op` does.
fn others(op: &Op) -> Vec<Op> {
    let mut others = match op.clone() {
        Op::MoveSystem { system, x, y } => vec![Op::MoveSystems {
            moves: vec![SystemMove { system, x, y }],
        }],
        Op::AddLane { a, b, bridge } => vec![
            Op::AddLanes {
                from: a,
                to: vec![(b, bridge)],
            },
            Op::AddLanePairs {
                lanes: vec![LanePair { a, b, bridge }],
            },
        ],
        Op::RemoveLane { a, b } => vec![
            Op::RemoveLanes {
                from: a,
                to: vec![b],
            },
            Op::RemoveLanePairs {
                lanes: vec![(a, b)],
            },
        ],
        Op::IsolateSystem { system } => vec![Op::IsolateSystems {
            systems: vec![system],
        }],
        Op::RemoveSystem { system } => vec![Op::RemoveSystems {
            systems: vec![system],
        }],
        Op::AddSystem {
            system: Some(system),
            x,
            y,
            name,
            initializer,
            spawn_weight,
            spawn_script,
        } => vec![Op::AddSystems {
            systems: vec![NewSystem {
                system,
                x,
                y,
                name,
                initializer,
                spawn_weight,
                spawn_script,
            }],
        }],
        Op::SetSurveyed {
            country,
            body,
            surveyed,
        } => vec![Op::SetSurveyedBodies {
            country,
            bodies: vec![body],
            surveyed,
        }],
        Op::AddVisitedSystem { country, system } => vec![Op::AddVisitedSystems {
            country,
            systems: vec![system],
        }],
        _ => Vec::new(),
    };
    if !matches!(op, Op::Batch { .. }) {
        others.push(Op::Batch {
            description: Message::text("one edit"),
            ops: vec![op.clone()],
        });
    }
    others
}

fn check(name: &str, opened: &Session, op: &Op) {
    let mut session = opened.clone();
    let result = session.apply(op.clone());
    result.unwrap_or_else(|e| panic!("{name}: {e}"));
    let (bytes, meta) = (current(&session), session.doc().meta());
    for other in others(op) {
        let mut session = opened.clone();
        let result = session.apply(other.clone());
        result.unwrap_or_else(|e| panic!("{name} as {other:?}: {e}"));
        let same = holds(&session, &bytes) && session.doc().meta() == meta;
        assert!(same, "{name} writes something else than {other:?}");
    }
}

#[test]
fn an_edit_writes_the_same_however_it_is_asked_for() {
    for example in one_of_each() {
        let name = example.name();
        if let Some(op) = &example.save {
            check(name, &(example.open_save)(), op);
        }
        if let Some(op) = &example.scenario {
            check(name, &examples::scenario(), op);
        }
    }
}
