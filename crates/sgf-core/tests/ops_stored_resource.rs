//! An empire's stored resources on the sample saves: the diff each change writes is
//! snapshotted, the reader and a reload of the edited bytes show the new amount, and the
//! inverse and undo write the original bytes back.

use sgf_core::document::Document;
use sgf_core::entity::get_stored_resources;
use sgf_core::ops::{Op, OpError};
use sgf_core::session::Session;

use crate::common;
use common::diff::{consistent_step, plain_report};
use common::{current, holds, open, open_3_4, open_4_5, open_4_6};

/// The player empire in every sample.
const PLAYER: u32 = 0;
/// A 4.6 country with an empty `standard_economy_module`.
const EMPTY_MODULE: u32 = 234_881_046;
/// A 4.5 pre-FTL civilisation, which has no `standard_economy_module`.
const PRIMITIVE: u32 = 34;
/// The resources the install defines before volatile motes, in its order.
const BEFORE_MOTES: [&str; 11] = [
    "energy",
    "minerals",
    "food",
    "physics_research",
    "society_research",
    "engineering_research",
    "influence",
    "unity",
    "trade",
    "consumer_goods",
    "alloys",
];

fn set(country: u32, resource: &str, amount: f64, after: &[&str]) -> Op {
    Op::SetStoredResource {
        country,
        resource: resource.to_owned(),
        amount,
        after: after.iter().map(|&key| key.to_owned()).collect(),
    }
}

/// What country `id` has of each resource, in file order; `None` without the module.
fn stored(doc: &Document, id: u32) -> Option<Vec<(String, f64)>> {
    let held = get_stored_resources(doc, id).expect("the country");
    held.map(|held| held.into_iter().map(|r| (r.resource, r.amount)).collect())
}

fn amount(doc: &Document, id: u32, resource: &str) -> Option<f64> {
    let held = stored(doc, id)?;
    held.iter().find(|(key, _)| key == resource).map(|r| r.1)
}

/// Round-trip and snapshot `op` on `session`, check the reader and a reload show its amount, then
/// set the amount back in its old place and check that writes the original bytes. Returns the
/// inverse.
fn change(mut session: Session, op: Op, snapshot: &str) -> Op {
    let Op::SetStoredResource {
        country,
        resource,
        amount: new,
        ..
    } = op.clone()
    else {
        unreachable!()
    };
    let held = stored(session.doc(), country).unwrap_or_default();
    let back = match held.iter().position(|(key, _)| *key == resource) {
        Some(at) => {
            let before: Vec<&str> = held[..at].iter().map(|(key, _)| key.as_str()).collect();
            set(country, &resource, held[at].1, &before)
        }
        None => set(country, &resource, 0.0, &[]),
    };
    let result = consistent_step(&mut session, snapshot, op);
    common::snapshot(snapshot, &plain_report(&session, &result));
    let expected = (new != 0.0).then_some(new);
    assert_eq!(amount(session.doc(), country, &resource), expected);
    let reloaded = Document::from_bytes(current(&session), session.doc().meta().to_vec())
        .expect("index the edit");
    assert_eq!(
        amount(&reloaded, country, &resource),
        expected,
        "{snapshot}"
    );
    session.apply(back).expect("set it back");
    assert!(
        holds(&session, session.doc().original()),
        "{snapshot}: set back"
    );
    result.inverse
}

#[test]
fn an_amount_is_replaced_and_the_inverse_carries_every_digit() {
    let inverse = change(open_4_5(), set(PLAYER, "energy", 60_000.0, &[]), "replaced");
    assert_eq!(inverse, set(PLAYER, "energy", 1073.44898, &[]));
    change(open(), set(PLAYER, "alloys", 0.5, &[]), "replaced_4_4");
    change(
        open_3_4(),
        set(PLAYER, "unity", 1000.25, &[]),
        "replaced_3_4",
    );
}

#[test]
fn a_new_resource_goes_after_the_ones_defined_before_it() {
    let motes = set(PLAYER, "volatile_motes", 250.0, &BEFORE_MOTES);
    let inverse = change(open(), motes.clone(), "added");
    assert_eq!(inverse, set(PLAYER, "volatile_motes", 0.0, &[]));
    change(open_3_4(), motes, "added_3_4");

    let before_trade = &BEFORE_MOTES[..8];
    let first = set(PLAYER, "a_mod_resource", 1.0, &["another"]);
    change(open_4_5(), first, "added_first");
    let mut session = open_4_6();
    session
        .apply(set(PLAYER, "physics_research", 12.0, &BEFORE_MOTES[..3]))
        .expect("add");
    session
        .apply(set(PLAYER, "trade", 7.0, before_trade))
        .expect("change");
    let keys: Vec<String> = stored(session.doc(), PLAYER)
        .expect("a module")
        .into_iter()
        .map(|(key, _)| key)
        .collect();
    assert_eq!(
        keys,
        [
            "energy",
            "minerals",
            "food",
            "physics_research",
            "influence",
            "unity",
            "trade",
            "consumer_goods",
            "alloys"
        ]
    );
}

#[test]
fn zero_takes_the_line_out_and_the_inverse_puts_it_back_in_its_place() {
    let inverse = change(open_4_6(), set(PLAYER, "food", 0.0, &[]), "removed");
    assert_eq!(inverse, set(PLAYER, "food", 400.0, &["energy", "minerals"]));
    change(open_3_4(), set(PLAYER, "energy", 0.0, &[]), "removed_3_4");
}

#[test]
fn a_module_without_a_block_gains_one_and_loses_it_with_its_last_line() {
    let energy = set(EMPTY_MODULE, "energy", 100.0, &[]);
    assert_eq!(stored(open_4_6().doc(), EMPTY_MODULE), Some(Vec::new()));
    let inverse = change(open_4_6(), energy.clone(), "block_added");
    assert_eq!(inverse, set(EMPTY_MODULE, "energy", 0.0, &[]));

    // A 3.x save keeps its braces beside the keys.
    let mut session = open_3_4();
    let keys = stored(session.doc(), PLAYER).expect("a module");
    let last = keys.len() - 1;
    for (key, _) in &keys[..last] {
        session.apply(set(PLAYER, key, 0.0, &[])).expect("remove");
    }
    let one_left = current(&session);
    let (key, amount) = &keys[last];
    let result = session.apply(set(PLAYER, key, 0.0, &[])).expect("remove");
    let text = String::from_utf8(current(&session)).expect("utf-8");
    assert!(text.contains("\t\t\tstandard_economy_module={\n\t\t\t}\n"));
    assert_eq!(result.inverse, set(PLAYER, key, *amount, &[]));
    session
        .apply(set(PLAYER, key, *amount, &[]))
        .expect("put the block back");
    assert!(holds(&session, &one_left));
}

#[test]
fn undo_and_redo_keep_the_bytes() {
    let mut session = open_4_5();
    session
        .apply(set(PLAYER, "energy", 5.0, &[]))
        .expect("replace");
    session
        .apply(set(PLAYER, "food", 0.0, &[]))
        .expect("remove");
    session
        .apply(set(PLAYER, "sr_zro", 3.0, &BEFORE_MOTES))
        .expect("add");
    let edited = current(&session);
    for _ in 0..3 {
        session.undo().expect("undo").expect("an op to undo");
    }
    assert!(holds(&session, session.doc().original()));
    assert!(!session.is_dirty());
    for _ in 0..3 {
        session.redo().expect("redo").expect("an op to redo");
    }
    assert!(holds(&session, &edited));
}

/// The 4.6 sample with its first `from` rewritten as `to`, as another tool might.
fn rewritten(from: &str, to: &str) -> Session {
    let sample = open_4_6();
    let text = String::from_utf8(sample.doc().original().to_vec()).expect("utf-8");
    assert!(text.contains(from), "{from:?}");
    let doc = Document::from_bytes(
        text.replacen(from, to, 1).into_bytes(),
        sample.doc().meta().to_vec(),
    )
    .expect("index the edit");
    Session::from_document(None, doc).expect("project the edit")
}

/// The player's food line in the 4.6 sample.
const FOOD: &str = "\n\t\t\t\t\tfood=400\n";
/// [`EMPTY_MODULE`]'s module.
const NO_BLOCK: &str = "\n\t\t\tstandard_economy_module=\n\t\t\t{\n\t\t\t}\n";

#[test]
fn an_inverse_is_the_same_op_only_where_that_writes_the_old_bytes() {
    let with_block = |block: &str| NO_BLOCK.replace("{\n", &format!("{{\n{block}"));
    let food = |amount| set(PLAYER, "food", amount, &[]);
    let energy = |amount| set(EMPTY_MODULE, "energy", amount, &[]);
    for (what, from, to, op, same_op) in [
        (
            "a negative amount",
            FOOD,
            FOOD.replace("400", "-50"),
            food(10.0),
            true,
        ),
        (
            "a negative amount taken out",
            FOOD,
            FOOD.replace("400", "-50"),
            food(0.0),
            true,
        ),
        (
            "a trailing zero",
            FOOD,
            FOOD.replace("400", "400.500"),
            food(10.0),
            false,
        ),
        (
            "a line of 0",
            FOOD,
            FOOD.replace("400", "0"),
            food(10.0),
            false,
        ),
        (
            "a repeated key",
            FOOD,
            FOOD.replace("\n\t", "\n\t\t\t\t\tfood=10\n\t"),
            food(0.0),
            false,
        ),
        (
            "a spaced line",
            FOOD,
            FOOD.replace('=', " = "),
            food(0.0),
            false,
        ),
        (
            "a spaced line given another amount",
            FOOD,
            FOOD.replace('=', " = "),
            food(10.0),
            true,
        ),
        (
            "a line indented otherwise",
            FOOD,
            FOOD.replace("\tfood", "food"),
            food(0.0),
            false,
        ),
        (
            "an empty block",
            NO_BLOCK,
            with_block("\t\t\t\tresources=\n\t\t\t\t{\n\t\t\t\t}\n"),
            energy(5.0),
            false,
        ),
        (
            "a block last in its module",
            NO_BLOCK,
            with_block("\t\t\t\tresources=\n\t\t\t\t{\n\t\t\t\t\tenergy=5\n\t\t\t\t}\n"),
            energy(0.0),
            true,
        ),
        (
            "a block with a line after it",
            NO_BLOCK,
            with_block(
                "\t\t\t\tresources=\n\t\t\t\t{\n\t\t\t\t\tenergy=5\n\t\t\t\t}\n\t\t\t\tlater=yes\n",
            ),
            energy(0.0),
            false,
        ),
    ] {
        let mut session = rewritten(from, &to);
        let result = session.apply(op).unwrap_or_else(|e| panic!("{what}: {e}"));
        assert_eq!(
            matches!(result.inverse, Op::SetStoredResource { .. }),
            same_op,
            "{what}: {:?}",
            result.inverse
        );
        session
            .undo()
            .unwrap_or_else(|e| panic!("{what}: undo: {e}"))
            .expect("an edit");
        assert!(holds(&session, session.doc().original()), "{what}");
    }
}

#[test]
fn a_negative_amount_is_written_and_a_negative_zero_is_none() {
    let inverse = change(
        open_4_6(),
        set(PLAYER, "food", -50.0, &[]),
        "replaced_negative",
    );
    assert_eq!(inverse, set(PLAYER, "food", 400.0, &[]));
    for none in [-0.0, -0.000001] {
        let mut session = open_4_6();
        session
            .apply(set(PLAYER, "food", none, &[]))
            .expect("remove");
        assert_eq!(amount(session.doc(), PLAYER, "food"), None);
        assert!(matches!(
            session.apply(set(PLAYER, "food", none, &[])),
            Err(OpError::Unchanged(_))
        ));
    }
}

#[test]
fn an_edit_that_changes_nothing_or_cannot_be_written_is_refused() {
    let mut session = open_4_5();
    for op in [
        set(PLAYER, "energy", 1073.44898, &[]),
        set(PLAYER, "energy", 1073.448981, &[]),
        set(PLAYER, "sr_zro", 0.0, &[]),
    ] {
        let error = session.apply(op.clone()).unwrap_err();
        assert!(matches!(error, OpError::Unchanged(_)), "{op:?}: {error:?}");
    }
    assert!(matches!(
        session.apply(set(999_999, "energy", 1.0, &[])),
        Err(OpError::UnknownCountry(999_999))
    ));
    assert!(matches!(
        session.apply(set(PRIMITIVE, "energy", 1.0, &[])),
        Err(OpError::NoStoredResources(PRIMITIVE))
    ));
    assert!(stored(session.doc(), PRIMITIVE).is_none());
    for amount in [f64::NAN, f64::INFINITY] {
        assert!(matches!(
            session.apply(set(PLAYER, "energy", amount, &[])),
            Err(OpError::NotFinite)
        ));
    }
    for resource in ["", "two words", "\"energy\"", "energy=5", "a{b"] {
        let error = session.apply(set(PLAYER, resource, 1.0, &[])).unwrap_err();
        assert!(
            matches!(
                error,
                OpError::EmptyText { .. } | OpError::InvalidText { .. }
            ),
            "{resource:?}: {error:?}"
        );
    }
    assert!(!session.doc().is_dirty());
}
