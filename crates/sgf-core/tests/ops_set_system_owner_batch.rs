//! Several systems given new owners at once, as the Territory tool sends them: a batch writes
//! what its members write one after another, and the details come out as built afresh.

use std::collections::BTreeSet;

use sgf_core::message::Message;
use sgf_core::ops::{NewName, Op};
use sgf_core::session::Session;

use crate::common;
use crate::ops_delete_system::open_4_6_edited;
use crate::ops_set_system_owner::{assert_fresh, hand};
use crate::ops_set_system_owner_colonies::occupied;
use crate::ops_set_system_owner_unowned::leave;
use common::edit::insert_after;
use common::{
    assert_refusals, current, holds, open, open_4_5, open_4_6, open_edited, planet_ids, warm,
};

type Open = fn() -> Session;

fn batch(ops: Vec<Op>) -> Op {
    let description = Message::new("ops.gave_systems")
        .arg("systems", "systems")
        .arg("to", "an empire");
    Op::Batch { description, ops }
}

/// Those of `ops` a session takes one after another, with that session and the systems they
/// touched.
fn one_by_one(open: Open, ops: impl IntoIterator<Item = Op>) -> (Vec<Op>, Session, BTreeSet<u32>) {
    let mut session = open();
    let mut touched = BTreeSet::new();
    let mut taken = Vec::new();
    for op in ops {
        if let Ok(result) = session.apply(op.clone()) {
            touched.extend(result.touched);
            taken.push(op);
        }
    }
    (taken, session, touched)
}

/// A batch of those of `ops` that are taken leaves the save, and tells the app, what they do one
/// after another. The details of every system are as built afresh when it is applied, undone and
/// redone. Returns how many ops the batch was sent and how many its inverse holds: members
/// written together have one between them.
#[track_caller]
fn assert_same_as_one_by_one(
    name: &str,
    open: Open,
    ops: Vec<Op>,
    at_least: usize,
) -> (usize, usize) {
    let (ops, singly, touched) = one_by_one(open, ops);
    let sent = ops.len();
    assert!(sent >= at_least, "{name}: {sent} of the ops");
    let mut session = warm(open());
    let loaded = current(&session);

    let result = session.apply(batch(ops)).expect(name);
    let written = current(&singly);
    assert!(holds(&session, &written), "{name}: other bytes");
    assert_eq!(session.graph().systems, singly.graph().systems, "{name}");
    let told: BTreeSet<u32> = result.touched.iter().copied().collect();
    assert_eq!(told, touched, "{name}");
    assert_fresh(&session, name);

    let undone = session.undo().expect(name).expect("an edit");
    assert!(holds(&session, &loaded), "{name}: undo left something");
    assert_eq!(undone.touched, result.touched, "{name}");
    assert_fresh(&session, name);

    let redone = session.redo().expect(name).expect("an edit");
    assert!(holds(&session, &written), "{name}: redo wrote other bytes");
    assert_eq!(redone.touched, result.touched, "{name}");
    assert_fresh(&session, name);

    let Op::Batch { ops: inverse, .. } = &result.inverse else {
        panic!("{name}: {:?}", result.inverse);
    };
    let steps = inverse.len();
    session.apply_inverse(result.inverse).expect(name);
    assert!(holds(&session, &loaded), "{name}: the inverse");
    assert_fresh(&session, name);
    (sent, steps)
}

/// Each sample, with two empires that can build outposts in it.
const SAMPLES: [(&str, Open, [u32; 2]); 3] = [
    ("4.4", open, [0, 1]),
    ("4.5", open_4_5, [0, 16_777_220]),
    ("4.6", open_4_6, [0, 251_658_242]),
];

/// The systems of `session` in order, each with its owner.
fn systems(session: &Session) -> Vec<(u32, Option<u32>)> {
    let systems = &session.graph().systems;
    let mut systems: Vec<_> = systems.values().map(|s| (s.id, s.owner)).collect();
    systems.sort_unstable();
    systems
}

/// Every system with an owner, colonies and capitals among them.
#[test]
fn many_systems_handed_over() {
    for (name, open, [to, _]) in SAMPLES {
        let owned = systems(&open()).into_iter().filter(|(_, o)| o.is_some());
        let ops = owned.map(|(system, _)| hand(system, to)).collect();
        let (sent, steps) = assert_same_as_one_by_one(name, open, ops, 15);
        assert!(steps < sent, "{name}: no two of {sent} written together");
    }
}

#[test]
fn many_unowned_systems_given() {
    for (name, open, to) in SAMPLES {
        let unowned = systems(&open()).into_iter().filter(|(_, o)| o.is_none());
        let ops = unowned.step_by(12).zip(to.into_iter().cycle());
        let ops = ops.map(|((system, _), to)| hand(system, to)).collect();
        let (sent, steps) = assert_same_as_one_by_one(name, open, ops, 15);
        assert!(steps < sent, "{name}: no two of {sent} written together");
    }
}

#[test]
fn many_systems_left() {
    for (name, open, _) in SAMPLES {
        let owned = systems(&open()).into_iter().filter(|(_, o)| o.is_some());
        let ops = owned.map(|(system, _)| leave(system)).collect();
        let (sent, steps) = assert_same_as_one_by_one(name, open, ops, 15);
        assert!(steps < sent, "{name}: no two of {sent} written together");
    }
}

/// Handed over, given and left in turn, to one empire and the other, and then some of the same
/// systems again.
#[test]
fn a_mixed_batch() {
    for (name, open, [one, other]) in SAMPLES {
        let systems = systems(&open());
        let (owned, unowned): (Vec<u32>, Vec<u32>) = (
            systems
                .iter()
                .filter(|s| s.1.is_some())
                .map(|s| s.0)
                .collect(),
            systems
                .iter()
                .filter(|s| s.1.is_none())
                .map(|s| s.0)
                .collect(),
        );
        let mut ops = Vec::new();
        for (pair, given) in owned
            .as_chunks::<2>()
            .0
            .iter()
            .zip(unowned.iter().step_by(7))
            .take(30)
        {
            ops.extend([hand(pair[0], one), hand(*given, one), leave(pair[1])]);
        }
        for system in owned.iter().chain(&unowned).step_by(9) {
            ops.extend([hand(*system, other), leave(*system), hand(*system, one)]);
        }
        assert_same_as_one_by_one(name, open, ops, 60);
    }
}

/// Country 3, which occupies the colony in system 137, loses its hold there and is given two
/// other systems of the same owner, so what it gains is written after what it loses.
#[test]
fn an_occupier_loses_and_gains_in_one_batch() {
    let session = occupied();
    let others = systems(&session).into_iter();
    let others = others.filter(|&(id, owner)| owner == Some(1) && ![99, 137].contains(&id));
    let mut ops = vec![hand(137, 0)];
    ops.extend(others.take(2).map(|(system, _)| hand(system, 3)));
    let counts = assert_same_as_one_by_one("occupied", occupied, ops, 3);
    assert_eq!(counts, (3, 2));
}

/// A rename of the receiver, which writes its country and stales no details, and one of a body in
/// a system about to change hands, which has them built again.
#[test]
fn an_op_of_another_kind_between_changes_of_owner() {
    let session = open();
    let capital = common::country(&session.graph().countries, 3).capital_system;
    let owned = systems(&session).into_iter();
    let owned = owned.filter(|&(id, owner)| owner == Some(3) && Some(id) != capital);
    let owned: Vec<u32> = owned.map(|(system, _)| system).take(3).collect();
    let bodies = planet_ids(&session, owned[2]);
    let name = "Renamed".to_owned();
    for (label, other) in [
        (
            "the empire renamed",
            Op::RenameEmpire {
                country: 1,
                name: name.clone(),
                value: None,
                custom_name: true,
            },
        ),
        (
            "a body renamed",
            Op::RenameBody {
                body: *bodies.last().expect("a body"),
                name: NewName::Literal(name),
            },
        ),
    ] {
        let ops = vec![
            hand(owned[0], 1),
            hand(owned[1], 1),
            other,
            hand(owned[2], 1),
            hand(3, 1),
        ];
        let counts = assert_same_as_one_by_one(label, open, ops, 5);
        assert_eq!(counts, (5, 3), "{label}");
    }
}

/// System 138 lists the stations of system 137 too, so its details change hands with them.
#[test]
fn a_fleet_another_system_lists_changes_hands_there() {
    let mut session = warm(open_edited(|gamestate| {
        insert_after(
            gamestate,
            &["\ngalactic_object=\n", "\n\t138=\n\t{\n"],
            "\t\tfleet_presence=\n\t\t{\n\t\t\t626 648 658 668 \n\t\t}\n",
        );
    }));
    let owners = |session: &Session| -> Vec<Option<u32>> {
        let details = session.details().expect("details");
        let fleets = &details.raw(138).expect("the system").fleets;
        fleets.iter().map(|fleet| fleet.owner).collect()
    };
    assert_eq!(owners(&session), [Some(1); 4]);
    session.apply(hand(137, 3)).expect("hand over");
    assert!(owners(&session).contains(&Some(3)));
    assert_fresh(&session, "handed over");
    session.undo().expect("undo").expect("an edit");
    assert_eq!(owners(&session), [Some(1); 4]);
    session.redo().expect("redo").expect("an edit");
    assert_fresh(&session, "redone");
}

/// The refusal is the one the member gives on its own, wherever it stands in the batch.
#[test]
fn a_batch_with_a_refused_member_writes_nothing() {
    let refused = [
        (hand(9999, 1), "system 9999 does not exist"),
        (hand(718, 9999), "country 9999 does not exist"),
        (
            leave(718),
            "Roschon #718 can't be made unowned: it has a colony",
        ),
        (hand(718, 3), "Roschon #718 is already empire #3's"),
    ];
    let mut session = warm(open());
    let graph = session.graph().clone();
    for (op, message) in refused {
        for at in 0..=4 {
            let mut ops = vec![hand(137, 0), hand(3, 0), leave(18), leave(63)];
            ops.insert(at, op.clone());
            assert_refusals(&mut session, [(batch(ops), message)]);
        }
    }
    assert_eq!(session.graph().systems, graph.systems);
    assert_eq!(session.graph().countries, graph.countries);
    assert_fresh(&session, "refused");
}

/// The arkship at system 402 holds the empire's capital with no colony aboard.
#[test]
fn a_batch_leaves_no_system_with_a_capital_arkship() {
    let mut session = open_4_6_edited(|gamestate| {
        insert_after(
            gamestate,
            &["\nstarbase_mgr=\n", "\n\t\t3=\n\t\t{\n"],
            "\t\t\ttype=\"sarkship_capital\"\n",
        );
    });
    let message = "Yillion #402 can't change hands: it holds an empire's capital";
    for ops in [[leave(67), leave(402)], [leave(402), leave(67)]] {
        assert_refusals(&mut session, [(batch(ops.into()), message)]);
    }
}
