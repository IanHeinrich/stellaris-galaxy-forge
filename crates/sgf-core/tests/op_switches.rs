//! Edits turned off by the known problems file, on the sample saves and the grammar
//! fixture: which versions, content and ops an entry covers, where the refusal is asked for
//! and that an edit already made can still be undone.

use std::path::Path;
use std::sync::Arc;

use serde_json::{Value, json};
use sgf_core::message::Message;
use sgf_core::ops::switches::{Harm, KnownProblem, Level, OpSwitches, Skipped};
use sgf_core::ops::{Op, OpError};
use sgf_core::session::Session;

use crate::common;
use common::fixture::GRAMMAR;
use common::{assert_refusals, current, open, open_4_6};

const CRASH: &str = "This edit can make the save crash when it loads.";
const APP: &str = "0.31.2";

/// An `off` entry for `ops`, with `more` fields over its own.
fn off(ops: &[&str], more: Value) -> Value {
    let mut entry = json!({
        "ops": ops,
        "level": "off",
        "harm": "crash",
        "title": "Moving a system",
        "issue": 317,
    });
    let fields = entry.as_object_mut().expect("an entry");
    fields.extend(more.as_object().expect("fields").clone());
    entry
}

fn read(problems: Vec<Value>) -> OpSwitches {
    let file = json!({ "format": 1, "checked": "4.6.2", "problems": problems });
    OpSwitches::parse(&file.to_string()).expect("a readable file")
}

fn switch(session: &mut Session, problems: Vec<Value>, installed: Option<&str>) {
    session.set_op_switches(Arc::new(read(problems)), installed, APP);
}

fn move_system() -> Op {
    Op::MoveSystem {
        system: 0,
        x: -150.0,
        y: 60.0,
    }
}

/// Whether `op` is turned off; an op refused for a reason of its own fails the test.
fn is_off(session: &Session, op: &Op) -> bool {
    match session.check_op(op) {
        None => false,
        Some(refused) if refused.key.starts_with("errors.op.turned_off.") => true,
        Some(refused) => panic!("{op:?}: {refused}"),
    }
}

#[test]
fn an_op_turned_off_is_refused_and_one_applied_before_is_undone_and_redone() {
    let mut session = open();
    let opened = current(&session);
    session.apply(move_system()).expect("nothing is off yet");
    let moved = current(&session);

    switch(
        &mut session,
        vec![off(&["MoveSystem"], json!({}))],
        Some("v4.6.2"),
    );
    let refusal = format!("Turned off in this version of Galaxy Forge. {CRASH}");
    let again = Op::MoveSystem {
        system: 1,
        x: 10.0,
        y: 20.0,
    };
    assert_refusals(&mut session, [(again.clone(), refusal.as_str())]);
    assert!(matches!(
        session.apply(again.clone()),
        Err(OpError::TurnedOff(problem)) if problem.issue == Some(317)
    ));
    assert_eq!(session.check_op(&again).expect("refused"), refusal);
    assert_eq!(session.describe_op(&again).expect_err("refused"), refusal);

    session.undo().expect("undo").expect("an edit to undo");
    assert_eq!(current(&session), opened);
    session.redo().expect("redo").expect("an edit to redo");
    assert_eq!(current(&session), moved);
    session.apply_inverse(again).expect("an inverse never asks");

    switch(&mut session, Vec::new(), Some("v4.6.2"));
    session.apply(move_system()).expect("turned on again");
}

#[test]
fn an_entry_is_in_force_for_the_versions_it_gives() {
    let early = || json!({ "game": [">=4.6, <4.6.3", ">=4.7"] });
    let save_4_6 = || json!({ "save": ["4.6.*"] });
    // The save is from 4.6.0 and the scenario from no version.
    let cases = [
        (early(), Some("Corona Borealis v4.6.2"), true, true),
        (early(), Some("v4.6.3"), false, false),
        (early(), Some("4.7"), true, true),
        (early(), Some("4.7.0-beta"), true, true),
        (early(), Some("v4.5.9"), false, false),
        (early(), None, true, false),
        (early(), Some("unreadable"), true, false),
        (json!({ "game": ">=4.7" }), None, false, false),
        (save_4_6(), Some("v4.7.0"), true, false),
        (json!({ "save": [">=4.7"] }), Some("v4.7.0"), false, false),
        (
            json!({ "save": ["4.6.*"], "game": [">=4.7"] }),
            Some("v4.6.2"),
            false,
            false,
        ),
        (json!({ "app": "<0.33.0" }), None, true, true),
        (json!({ "app": ["<0.31.2"] }), None, false, false),
        (json!({}), None, true, true),
    ];
    let mut save = open_4_6();
    let mut scenario = GRAMMAR.open();
    for (fields, installed, on_save, on_scenario) in cases {
        let name = format!("{fields} with {installed:?} installed");
        let entry = off(&["MoveSystem"], fields);
        for (session, system, expected) in
            [(&mut save, 0, on_save), (&mut scenario, 2, on_scenario)]
        {
            switch(session, vec![entry.clone()], installed);
            let op = Op::MoveSystem {
                system,
                x: 11.0,
                y: 22.0,
            };
            assert_eq!(is_off(session, &op), expected, "{name}");
            assert_eq!(session.known_problems().len(), usize::from(expected));
        }
    }
}

#[test]
fn the_refusal_says_the_version_the_harm_and_whether_an_update_helps() {
    let mut session = open_4_6();
    let game = "Turned off for Stellaris";
    for (fields, installed, expected) in [
        (
            json!({ "game": [">=4.7"] }),
            Some("v4.7.0"),
            format!("{game} 4.7. {CRASH}"),
        ),
        (
            json!({ "game": [">=4.6"], "app": ["<0.33.0"] }),
            Some("v4.6.2"),
            format!("{game} 4.6.2. {CRASH} Update Galaxy Forge to use it."),
        ),
        (
            json!({ "save": ["4.6.*"], "harm": "lost" }),
            Some("v4.7.0"),
            format!("{game} 4.6. This edit can remove things it shouldn't."),
        ),
        (
            json!({ "app": ["<0.33.0"], "harm": "wrong" }),
            None,
            "Turned off in this version of Galaxy Forge. This edit doesn't work properly in the \
             game. Update Galaxy Forge to use it."
                .to_owned(),
        ),
        (
            json!({ "app": [">=0.31.0"] }),
            None,
            format!("Turned off in this version of Galaxy Forge. {CRASH}"),
        ),
        (
            json!({ "game": [">=4.7"], "app": ["<0.33.0"], "harm": "unchecked", "issue": null }),
            Some("v4.7.0"),
            format!("{game} 4.7 until it has been checked."),
        ),
    ] {
        switch(&mut session, vec![off(&["MoveSystem"], fields)], installed);
        assert_refusals(&mut session, [(move_system(), expected.as_str())]);
    }

    let fixed = off(&["MoveSystem"], json!({ "app": ["<0.33.0"] }));
    let unfixed = off(&["MoveSystem"], json!({}));
    switch(&mut session, vec![fixed, unfixed], None);
    let expected = format!("Turned off in this version of Galaxy Forge. {CRASH}");
    assert_refusals(&mut session, [(move_system(), expected.as_str())]);
}

#[test]
fn an_entry_with_content_covers_only_an_op_that_names_it() {
    let deposit = |kind: &str| Op::AddDeposit {
        body: 2,
        kind: kind.to_owned(),
    };
    let modifier = |modifier: &str| Op::AddBodyModifier {
        body: 749,
        modifier: modifier.to_owned(),
        days: vec![-1],
        feature: None,
        flags: Vec::new(),
    };
    // The shell fills in what the types of the other rows on the body leave.
    let delete_gateway: Op = serde_json::from_value(json!({
        "type": "DeleteMegastructure",
        "megastructure": 3,
        "marks": { "gateway_final": { "flags": ["gateway_flag"], "furnace_model": false } },
    }))
    .expect("an op");
    let mut session = open();
    for (content, op, expected) in [
        ("d_minerals_3", deposit("d_minerals_3"), true),
        ("d_minerals", deposit("d_minerals_3"), false),
        ("d_minerals_*", deposit("d_minerals_3"), true),
        ("*_3", deposit("d_minerals_3"), true),
        ("d_*als*3", deposit("d_minerals_3"), true),
        ("d_*energy*3", deposit("d_minerals_3"), false),
        ("d_minerals_3*3", deposit("d_minerals_3"), false),
        ("AddDeposit", deposit("d_minerals_3"), false),
        ("gateway_*", delete_gateway.clone(), false),
        ("terraforming_*", modifier("terraforming_candidate"), true),
        ("d_minerals_*", modifier("terraforming_candidate"), false),
    ] {
        let entry = off(
            &["AddDeposit", "AddBodyModifier", "DeleteMegastructure"],
            json!({ "content": content }),
        );
        switch(&mut session, vec![entry], None);
        assert_eq!(
            session.known_problem(&op).is_some(),
            expected,
            "{content} on {op:?}"
        );
    }
}

#[test]
fn an_op_is_off_when_any_op_it_is_made_of_is() {
    let batch = Op::Batch {
        description: Message::new("ops.moved").arg("what", "two"),
        ops: vec![
            move_system(),
            Op::AddLane {
                a: 0,
                b: 1,
                bridge: false,
            },
        ],
    };
    let turn = |nebulae| Op::RotateSystems {
        systems: vec![438, 623, 164],
        pivot: (0.0, 0.0),
        degrees: 10.0,
        nebulae,
    };
    let turn_batch = Op::Batch {
        description: Message::new("ops.moved").arg("what", "two"),
        ops: vec![move_system(), turn(true)],
    };
    let refusal = format!("Turned off in this version of Galaxy Forge. {CRASH}");
    let mut session = open();
    for (name, op) in [
        ("AddLane", batch.clone()),
        ("MoveSystems", turn(false)),
        ("MoveNebula", turn(true)),
        ("RotateSystems", turn_batch.clone()),
        ("MoveSystems", turn_batch),
    ] {
        switch(&mut session, vec![off(&[name], json!({}))], None);
        assert_refusals(&mut session, [(op.clone(), refusal.as_str())]);
        assert_eq!(session.check_op(&op).expect("refused"), refusal);
        assert_eq!(session.describe_op(&op).expect_err("refused"), refusal);
    }

    switch(&mut session, vec![off(&["MoveNebula"], json!({}))], None);
    assert_eq!(
        session
            .check_op(&batch)
            .expect("a batch cannot be checked")
            .key,
        "errors.check.batch"
    );
    session.apply(batch).expect("no member is off");
    session
        .apply(turn(false))
        .expect("it leaves the nebulae where they are");
}

#[test]
fn a_warned_op_applies_and_an_off_entry_wins_over_a_warning() {
    let warned = off(
        &["MoveSystem"],
        json!({ "level": "warn", "game": [">=4.7"], "content": "sol_*" }),
    );
    let warned_whole = off(&["MoveSystem"], json!({ "level": "warn" }));
    let mut session = open();
    switch(
        &mut session,
        vec![warned, warned_whole.clone()],
        Some("4.7"),
    );
    assert_eq!(
        session.known_problems()[0],
        KnownProblem {
            ops: vec!["MoveSystem".to_owned()],
            content: Some("sol_*".to_owned()),
            level: Level::Warn,
            harm: Harm::Crash,
            title: "Moving a system".to_owned(),
            issue: Some(317),
            version: Some("4.7".to_owned()),
            fixed_by_update: false,
            message: Message::new("errors.op.warned.game").arg("version", "4.7"),
        }
    );
    assert_eq!(
        session
            .known_problem(&move_system())
            .expect("warned")
            .content,
        None
    );
    assert_eq!(session.check_op(&move_system()), None);
    let warned = session.known_problem(&move_system());
    let applied = session
        .apply(move_system())
        .expect("a warning refuses nothing");
    assert_eq!(applied.warning, warned);
    let undone = session.undo().expect("undo").expect("something to undo");
    assert_eq!(undone.warning, None);
    session.redo().expect("redo");

    switch(
        &mut session,
        vec![
            warned_whole,
            off(&["RenameSystem", "MoveSystem"], json!({})),
        ],
        None,
    );
    assert!(is_off(
        &session,
        &Op::MoveSystem {
            system: 1,
            x: 10.0,
            y: 20.0,
        }
    ));
    let known = session.known_problem(&move_system()).expect("known");
    assert_eq!((known.level, known.version), (Level::Off, None));
    let member = Op::Batch {
        description: Message::new("ops.moved").arg("what", "one"),
        ops: vec![move_system()],
    };
    assert!(session.known_problem(&member).is_some());
    assert!(
        session
            .known_problem(&Op::IsolateSystem { system: 0 })
            .is_none()
    );
}

#[test]
fn a_guess_gives_way_to_a_problem_that_was_seen() {
    let guess = off(
        &["MoveSystem"],
        json!({ "game": [">=4.7"], "harm": "unchecked", "issue": null }),
    );
    let seen = off(&["MoveSystem"], json!({ "game": [">=4.7"] }));
    let mut session = open();
    switch(&mut session, vec![guess.clone()], Some("4.6.2"));
    assert!(!is_off(&session, &move_system()));
    switch(&mut session, vec![guess.clone()], Some("4.7.1"));
    let refused = session.check_op(&move_system()).expect("refused");
    assert_eq!(
        refused,
        "Turned off for Stellaris 4.7.1 until it has been checked."
    );
    switch(&mut session, vec![guess, seen], Some("4.7.1"));
    let known = session.known_problem(&move_system()).expect("known");
    assert_eq!((known.harm, known.issue), (Harm::Crash, Some(317)));
}

#[test]
fn a_file_from_a_newer_version_keeps_the_entries_it_can_read() {
    let switches = read(vec![
        off(&["SummonLeviathan", "MoveSystem"], json!({})),
        off(&["RenameSystem"], json!({ "level": "ask" })),
        off(&["RenameSystem"], json!({ "harm": "slow" })),
        off(&["RenameSystem"], json!({ "platform": "linux" })),
        off(&["RenameSystem"], json!({ "game": ["after 4.7"] })),
        json!("a note"),
        off(&["RenameSystem"], json!({ "game": null })),
        off(&["RenameSystem"], json!({ "save": null })),
        off(&["RenameSystem"], json!({ "app": null })),
        off(&["RenameSystem"], json!({ "content": null })),
        off(&["RenameSystem"], json!({ "harm": "unchecked" })),
        off(&["SummonLeviathan"], json!({})),
    ]);
    assert_eq!(switches.checked(), Some("4.6.2"));
    let skipped: Vec<(usize, bool)> = switches
        .skipped()
        .iter()
        .map(|skipped| match skipped {
            Skipped::Entry { index, .. } => (*index, true),
            Skipped::Op { index, .. } => (*index, false),
        })
        .collect();
    assert_eq!(
        skipped,
        [
            (0, false),
            (1, true),
            (2, true),
            (3, true),
            (4, true),
            (5, true),
            (6, true),
            (7, true),
            (8, true),
            (9, true),
            (10, true),
            (11, false)
        ]
    );
    let mut session = open();
    session.set_op_switches(Arc::new(switches), Some("4.7"), APP);
    let ops: Vec<_> = session
        .known_problems()
        .into_iter()
        .map(|problem| problem.ops)
        .collect();
    assert_eq!(ops, [vec!["MoveSystem"]]);
    assert!(is_off(&session, &move_system()));

    for unusable in [
        r#"{ "format": 2, "checked": "4.6.2", "problems": [] }"#,
        r#"{ "checked": "4.6.2", "problems": [] }"#,
        r#"{ "format": 1, "checked": "4.6.2" }"#,
        "<html>",
        "",
    ] {
        assert!(OpSwitches::parse(unusable).is_err(), "{unusable}");
    }
}

#[test]
fn restoring_a_backup_keeps_what_is_off_and_reads_the_backups_own_version() {
    let dir = tempfile::tempdir().unwrap();
    let samples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    let path = dir.path().join("campaign.sav");
    let backup = dir.path().join("campaign.sav.bak-20260101-000000");
    std::fs::copy(samples.join("4.6-day-one.sav"), &path).unwrap();
    std::fs::copy(samples.join("4.4-early.sav"), &backup).unwrap();
    let mut session = Session::open(&path).expect("open the 4.6 save");
    let nebula = Op::RenameNebula {
        index: 0,
        name: "Veil".to_owned(),
    };
    switch(
        &mut session,
        vec![
            off(&["RenameNebula"], json!({ "game": [">=4.6"] })),
            off(&["MoveSystem"], json!({ "save": [">=4.4, <4.5"] })),
        ],
        Some("v4.6.2"),
    );
    assert!(is_off(&session, &nebula));
    assert!(!is_off(&session, &move_system()));

    session.restore(&backup, false, |_| {}).expect("restore");

    assert!(is_off(&session, &nebula), "the install is the same");
    assert!(
        is_off(&session, &move_system()),
        "the save is now a 4.4 one"
    );
}

#[test]
fn a_problem_in_force_says_what_the_player_reads() {
    let entry = |level: &str, more: Value| {
        let mut entry = off(&["MoveSystem"], more);
        entry["level"] = json!(level);
        entry
    };
    let mut session = open_4_6();
    for (level, fields, expected) in [
        (
            "warn",
            json!({ "game": [">=4.7"] }),
            "This edit may not work properly in Stellaris 4.7.",
        ),
        (
            "warn",
            json!({ "game": [">=4.7"], "harm": "unchecked" }),
            "This edit hasn't been checked with Stellaris 4.7 yet.",
        ),
        (
            "warn",
            json!({ "app": ["<0.33.0"], "harm": "wrong" }),
            "This edit may not work properly in this version of Galaxy Forge.",
        ),
        (
            "off",
            json!({ "game": [">=4.7"], "harm": "unchecked" }),
            "Turned off for Stellaris 4.7 until it has been checked.",
        ),
    ] {
        switch(&mut session, vec![entry(level, fields)], Some("v4.7.0"));
        let [problem] = &session.known_problems()[..] else {
            panic!("one problem in force");
        };
        assert_eq!(problem.message, expected);
        let known = session.known_problem(&move_system()).expect("known");
        assert_eq!(&known, problem);
    }
}

#[test]
fn a_document_lists_only_the_problems_of_the_edits_it_takes() {
    let problems = vec![
        off(&["DeleteSystem", "RenameSystem"], json!({})),
        off(&["MoveBody"], json!({})),
        off(&["SetSpawnWeight"], json!({ "level": "warn" })),
        off(&["Batch"], json!({ "app": ["<0.33.0"] })),
        off(&["RenameNebula"], json!({})),
    ];
    let listed = |session: &mut Session, problems: &[Value]| -> Vec<Vec<String>> {
        switch(session, problems.to_vec(), None);
        let known = session.known_problems();
        known.into_iter().map(|problem| problem.ops).collect()
    };
    assert_eq!(
        listed(&mut GRAMMAR.open(), &problems),
        [
            vec!["RenameSystem"],
            vec!["RenameNebula"],
            vec!["Batch"],
            vec!["SetSpawnWeight"]
        ],
        "the ones that are off first, and those an update fixes after the rest"
    );
    assert_eq!(
        listed(&mut open(), &problems),
        [
            vec!["DeleteSystem", "RenameSystem"],
            vec!["MoveBody"],
            vec!["RenameNebula"],
            vec!["Batch"]
        ]
    );
}

#[test]
fn a_game_newer_than_the_one_checked_is_named_by_its_first_two_numbers() {
    let mut session = open_4_6();
    for (installed, expected) in [
        (Some("Cygnus v4.7.1"), Some("4.7")),
        (Some("v5.0.0"), Some("5.0")),
        (Some("v4.6.9"), None),
        (Some("v4.5.0"), None),
        (Some("unreadable"), None),
        (None, None),
    ] {
        switch(&mut session, Vec::new(), installed);
        assert_eq!(
            session.unchecked_game().as_deref(),
            expected,
            "{installed:?}"
        );
    }
    session.set_op_switches(Arc::new(OpSwitches::default()), Some("v4.7.0"), APP);
    assert_eq!(session.unchecked_game(), None, "no list was read");
}

#[test]
fn an_edit_since_the_last_save_counts_as_off_when_any_part_of_it_is() {
    let made_off = |session: &Session| -> Vec<(usize, String)> {
        let edits = session.turned_off_edits();
        edits
            .into_iter()
            .map(|edit| (edit.entry.seq, edit.problem.title))
            .collect()
    };
    let moving = |fields| off(&["MoveSystems"], fields);
    let mut session = open();
    let turn = Op::RotateSystems {
        systems: vec![438, 623, 164],
        pivot: (0.0, 0.0),
        degrees: 10.0,
        nebulae: true,
    };
    session
        .apply(Op::Batch {
            description: Message::new("ops.moved").arg("what", "two"),
            ops: vec![move_system(), turn.clone()],
        })
        .expect("nothing is off yet");
    session.apply(turn).expect("nothing is off yet");
    session
        .apply(Op::RenameEmpire {
            country: 0,
            name: "Kel".to_owned(),
            value: None,
            custom_name: true,
        })
        .expect("nothing is off yet");
    assert_eq!(made_off(&session), []);

    switch(&mut session, vec![moving(json!({ "level": "warn" }))], None);
    assert_eq!(made_off(&session), [], "a warned edit is not off");

    switch(&mut session, vec![moving(json!({}))], None);
    let title = || "Moving a system".to_owned();
    assert_eq!(made_off(&session), [(1, title()), (2, title())]);

    switch(&mut session, vec![off(&["MoveSystem"], json!({}))], None);
    assert_eq!(made_off(&session), [(1, title())]);

    switch(&mut session, vec![moving(json!({}))], None);
    session.undo().expect("undo").expect("the rename");
    session.undo().expect("undo").expect("the turn");
    assert_eq!(
        made_off(&session),
        [(1, title())],
        "an edit undone is not one"
    );

    let dir = tempfile::tempdir().expect("a folder");
    session.save_as(dir.path().join("saved.sav")).expect("save");
    assert_eq!(made_off(&session), [], "the file holds it now");
    session.redo().expect("redo").expect("the turn");
    assert_eq!(made_off(&session), [(2, title())]);
}

#[test]
fn an_edit_with_several_ops_turned_off_reports_the_worst_harm() {
    let mut session = open();
    session
        .apply(Op::Batch {
            description: Message::new("ops.moved").arg("what", "two"),
            ops: vec![
                move_system(),
                Op::RenameEmpire {
                    country: 0,
                    name: "Kel".to_owned(),
                    value: None,
                    custom_name: true,
                },
            ],
        })
        .expect("nothing is off yet");
    let moving = |harm| off(&["MoveSystem"], json!({ "harm": harm }));
    let renaming = |harm| off(&["RenameEmpire"], json!({ "harm": harm }));
    for (problems, worst) in [
        (vec![moving("wrong"), renaming("crash")], Harm::Crash),
        (vec![moving("lost"), renaming("crash")], Harm::Crash),
        (vec![moving("wrong"), renaming("lost")], Harm::Lost),
        (vec![moving("crash"), renaming("wrong")], Harm::Crash),
    ] {
        switch(&mut session, problems, None);
        let edits = session.turned_off_edits();
        assert_eq!(edits.len(), 1);
        assert_eq!(edits[0].problem.harm, worst);
    }
}
