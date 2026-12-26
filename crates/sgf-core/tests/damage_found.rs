//! Damage that only an edit comes upon: no page shows the entry, so opening the save doesn't look
//! at it. Whatever a refusal names is in the issues, and in the lines for the log, from then on.

use sgf_core::ops::Op;
use sgf_core::session::Session;

use crate::common;
use common::damage::{empty, rewrite, row, section, spoil};
use common::{SAMPLE_4_6, current, open_edited_sample, warm};

fn unread(session: &Session) -> Vec<String> {
    let issues = session.validate();
    let unread = issues
        .iter()
        .filter(|issue| issue.code.as_str() == "entry_skipped");
    unread.map(|issue| issue.message.to_string()).collect()
}

fn opened(damage: impl Fn(&mut String)) -> Session {
    warm(open_edited_sample(SAMPLE_4_6, |gamestate, _| {
        damage(gamestate);
    }))
}

/// `op` is refused for `entry`, and `listed` are the issues and the lines for the log after it.
#[track_caller]
fn found(damage: impl Fn(&mut String), op: &Op, entry: &str, listed: &[&str], log: &[&str]) {
    let refused = format!("{entry} is damaged, so this can't be done. See Issues.");
    let mut session = opened(&damage);
    assert_eq!(unread(&session), [""; 0], "{entry} before");
    let error = session.apply(op.clone()).expect_err("refused");
    assert_eq!(error.to_string(), refused);
    assert_eq!(unread(&session), listed);
    assert_eq!(session.damaged(), log);
    // Asking whether the edit would be refused finds it too.
    let session = opened(&damage);
    let checked = session.check_op(op).map(|refused| refused.to_string());
    assert_eq!(checked, Some(refused));
    assert_eq!(unread(&session), listed);
}

const fn delete(system: u32) -> Op {
    Op::DeleteSystem { system }
}

#[test]
fn a_row_a_refusal_names_is_an_issue_from_then_on() {
    for (section, id, op, entry, log) in [
        (
            "pop_groups",
            27,
            delete(5),
            "Pop group #27",
            "pop_groups 27",
        ),
        (
            "leaders",
            234_881_082,
            delete(86),
            "Leader #234881082",
            "leaders 234881082",
        ),
        ("army", 0, delete(121), "Army #0", "army 0"),
        (
            "ambient_object",
            258,
            Op::MoveSystem {
                system: 166,
                x: -200.0,
                y: 0.0,
            },
            "Space object #258",
            "ambient_object 258",
        ),
    ] {
        let at = id.to_string().len() + "=\n\t{\nspoilt=".len();
        found(
            |gamestate| spoil(gamestate, section, id),
            &op,
            entry,
            &[&format!("{entry} is damaged")],
            &[&format!("{log}: '=' after '=' at byte {at}")],
        );
    }
}

/// The table is read whole, so each of its rows that can't be read is known.
#[test]
fn every_damaged_row_of_the_table_is_listed_with_the_one_named() {
    let mut session = opened(|gamestate| {
        spoil(gamestate, "army", 0);
        spoil(gamestate, "army", 1);
    });
    session.apply(delete(121)).expect_err("refused");
    assert_eq!(
        unread(&session),
        ["Army #0 is damaged", "Army #1 is damaged"]
    );
}

#[test]
fn a_section_a_refusal_names_is_an_issue_from_then_on() {
    for (section, entry) in [
        ("construction", "The list of build queues"),
        ("council_positions", "The list of council positions"),
    ] {
        found(
            |gamestate| empty(gamestate, section),
            &delete(5),
            entry,
            &[&format!("{entry} is damaged")],
            &[&format!("{section}: expected a block")],
        );
    }
}

/// The only row of a table in a table has lost its id, which hides it.
#[test]
fn a_table_whose_only_row_lost_its_id_is_damaged_once_an_edit_reads_it() {
    let one = "council_positions=\n{\n\tcouncil_positions=\n\t{\n\t\t=\n\t\t{\n\t\t}\n\t}\n}";
    let entry = "The list of council positions";
    let mut session = opened(|gamestate| {
        let positions = section(gamestate, "council_positions");
        gamestate.replace_range(positions, one);
    });
    let refused = session.apply(delete(5)).expect_err("refused");
    let said = format!("{entry} is damaged");
    assert_eq!(
        refused.to_string(),
        format!("{said}, so this can't be done. See Issues.")
    );
    assert_eq!(unread(&session), [said]);
}

/// The scan goes past an `=` that has no key, so the save opens and the section shows less.
#[test]
fn a_section_with_an_equals_sign_out_of_place_is_damaged_from_the_start() {
    let sectors = |gamestate: &mut String| {
        let sector = row(gamestate, "sectors", 0);
        gamestate.replace_range(sector.start..sector.start + "\t0=".len(), "\t=");
    };
    let stray = |key: &'static str| {
        move |gamestate: &mut String| {
            let head = format!("\n{key}=\n{{");
            let at = gamestate.find(&head).expect("the section") + head.len();
            gamestate.insert_str(at, " = ");
        }
    };
    type Damage<'d> = &'d dyn Fn(&mut String);
    let cases: [(Damage, &str); 4] = [
        (&sectors, "The list of sectors"),
        (&stray("construction"), "The list of build queues"),
        (&stray("trade_deal"), "The trade_deal section of the save"),
        // The galaxy lists this one itself.
        (&stray("player"), "The list of players"),
    ];
    for (damage, entry) in cases {
        let mut before = Vec::new();
        let session = open_edited_sample(SAMPLE_4_6, |gamestate, _| {
            damage(gamestate);
            before = gamestate.clone().into_bytes();
        });
        assert_eq!(unread(&session), [format!("{entry} is damaged")]);
        assert_eq!(session.damaged().len(), 1, "{entry}");
        assert_eq!(current(&session), before, "{entry}");
        assert_eq!(unread(&warm(session)), [format!("{entry} is damaged")]);
    }
}

/// The edit writes over a part that isn't there, or reads one it needs.
#[test]
fn an_edit_of_a_damaged_entry_is_refused_by_its_name() {
    let mut session = opened(|gamestate| {
        rewrite(
            gamestate,
            "galactic_object",
            1,
            "coordinate=",
            "coordinates=",
        );
        spoil(gamestate, "country", 0);
    });
    let mut refusal = |op: Op| session.apply(op).expect_err("refused").to_string();
    let moved = Op::MoveSystem {
        system: 1,
        x: 200.0,
        y: 0.0,
    };
    assert_eq!(
        refusal(moved),
        "Elgerot #1 is damaged, so this can't be done. See Issues."
    );
    let given = Op::SetSystemOwner {
        system: 5,
        country: Some(0),
    };
    assert_eq!(
        refusal(given),
        "Red Giant Empire #0 is damaged, so this can't be done. See Issues."
    );
}
