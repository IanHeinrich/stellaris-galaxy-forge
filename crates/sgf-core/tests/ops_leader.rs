//! A leader's level, age and name on the sample saves: the diff each change writes is
//! snapshotted, the leader reads as changed, and the inverse and undo write the original bytes
//! back.

use sgf_core::entity::views::{EntityAddr, EntityKind};
use sgf_core::entity::{get_entity_source, get_leaders};
use sgf_core::ops::{Op, OpError, SavedTable};
use sgf_core::projections::galaxy::LocalisedNames;
use sgf_core::session::Session;
use sgf_core::views::leaders::LeaderView;

use crate::common;
use common::diff::snapshot_step;
use common::{Refused, current, holds, open, open_3_4, open_4_5, open_4_6};

/// The player empire in every sample.
const PLAYER: u32 = 0;
/// The player's ruler in each sample, whose `design` repeats the name.
pub const RULER_3_4: u32 = 0;
const RULER_4_4: u32 = 671_088_662;
pub const RULER_4_5: u32 = 587_202_589;
pub const RULER_4_6: u32 = 318_767_134;
/// The 4.4 player's scientist, level 2 with experience and 37 in 2206.
pub const SCIENTIST: u32 = 687_865_873;
/// A dead leader of the 4.4 sample, `178=none`.
pub const DEAD: u32 = 178;
/// A leader of the 4.4 sample no empire owns.
const CANDIDATE: u32 = 603_979_777;

pub fn level(leader: u32, level: u32) -> Op {
    level_offering(leader, level, &[])
}

pub fn level_offering(leader: u32, level: u32, offer: &[&str]) -> Op {
    Op::SetLeaderLevel {
        leader,
        level,
        offer: offer.iter().map(|&key| key.to_owned()).collect(),
    }
}

fn age(leader: u32, age: u32) -> Op {
    Op::SetLeaderAge { leader, age }
}

fn rename(leader: u32, name: &str) -> Op {
    Op::RenameLeader {
        leader,
        name: name.to_owned(),
    }
}

pub fn read(session: &Session, leader: u32) -> LeaderView {
    get_leaders(session.doc(), session.graph(), PLAYER)
        .expect("the player")
        .into_iter()
        .find(|l| l.id == leader)
        .unwrap_or_else(|| panic!("leader {leader}"))
}

/// Round-trip and snapshot `op` on `session`, then check that its inverse writes the original
/// bytes and is the same op exactly when `same_op`. Returns the player's `leader` as edited.
#[track_caller]
pub fn change(
    mut session: Session,
    op: Op,
    leader: u32,
    same_op: bool,
    snapshot: &str,
) -> LeaderView {
    let result = snapshot_step(&mut session, snapshot, op.clone());
    let edited = read(&session, leader);
    undone_by_inverse(session, &op, result.inverse, same_op, snapshot);
    edited
}

#[track_caller]
fn undone_by_inverse(mut session: Session, op: &Op, inverse: Op, same_op: bool, what: &str) {
    assert_eq!(
        inverse.name() == op.name(),
        same_op,
        "{what}: the inverse is {inverse:?}"
    );
    assert!(same_op || matches!(inverse, Op::RestoreEntities { .. }));
    session.undo().expect("undo").expect("the edit");
    assert!(holds(&session, session.doc().original()), "{what}");
}

#[test]
fn a_raised_leader_keeps_its_experience_and_a_lowered_one_loses_it() {
    let raised = change(
        open_4_6(),
        level(RULER_4_6, 5),
        RULER_4_6,
        true,
        "raised_4_6",
    );
    assert_eq!((raised.level, raised.experience), (5, 0.0));
    let raised = change(open(), level(SCIENTIST, 12), SCIENTIST, false, "raised_4_4");
    assert_eq!((raised.level, raised.experience), (12, 723.0));
    let lowered = change(open(), level(SCIENTIST, 1), SCIENTIST, false, "lowered_4_4");
    assert_eq!((lowered.level, lowered.experience), (1, 0.0));
    let raised = change(
        open_4_5(),
        level(RULER_4_5, 3),
        RULER_4_5,
        false,
        "raised_4_5",
    );
    assert_eq!((raised.level, raised.experience), (3, 168.0));
    let lowered = change(
        open_3_4(),
        level(RULER_3_4, 1),
        RULER_3_4,
        false,
        "lowered_3_4",
    );
    assert_eq!((lowered.level, lowered.experience), (1, 0.0));
}

#[test]
fn an_age_is_the_one_the_leader_has_today() {
    // On 2206.11.16 the 4.4 sample is six whole years past the leader's date.
    assert_eq!(read(&open(), SCIENTIST).age, 37);
    let older = change(open(), age(SCIENTIST, 60), SCIENTIST, true, "older_4_4");
    assert_eq!(older.age, 60);
    let least = change(open(), age(SCIENTIST, 6), SCIENTIST, true, "least_4_4");
    assert_eq!(least.age, 6);
    for (session, ruler, snapshot) in [
        (open_3_4(), RULER_3_4, "older_3_4"),
        (open_4_5(), RULER_4_5, "older_4_5"),
        (open_4_6(), RULER_4_6, "older_4_6"),
    ] {
        assert_eq!(
            change(session, age(ruler, 70), ruler, true, snapshot).age,
            70
        );
    }
}

#[test]
fn a_leader_younger_than_the_years_since_its_date_gets_a_birthday() {
    for (session, leader, young, snapshot) in [
        (open(), SCIENTIST, 5, "birthday_4_4"),
        (open(), SCIENTIST, 0, "newborn_4_4"),
        (open_4_5(), RULER_4_5, 0, "newborn_4_5"),
    ] {
        let edited = change(session, age(leader, young), leader, false, snapshot);
        assert_eq!(edited.age, young, "{snapshot}");
    }

    // The leader has its birthday now, so a greater age is counted on from it.
    let mut session = open();
    session.apply(age(SCIENTIST, 5)).expect("young");
    let young = current(&session);
    let older = session.apply(age(SCIENTIST, 25)).expect("older");
    assert_eq!(read(&session, SCIENTIST).age, 25);
    assert_eq!(older.inverse, age(SCIENTIST, 5));
    session.apply(age(SCIENTIST, 5)).expect("young again");
    assert!(holds(&session, &young));
}

/// The 4.4 sample with its scientist, whose `age` is `stored` on `since`, given `frozen` days in
/// which it did not age.
fn frozen(stored: u32, since: &str, frozen: i64) -> Session {
    let line = format!("\n\t\tdays_frozen={frozen}\n\t\ttraits=");
    let session = rewritten_with(|leader| {
        leader
            .replacen("\n\t\ttraits=", &line, 1)
            .replacen("age=31", &format!("age={stored}"), 1)
            .replacen(
                "date=\t\t\"2200.01.01\"",
                &format!("date=\t\t\"{since}\""),
                1,
            )
    });
    assert!(
        leader_text(&session).contains(&line),
        "the days are written"
    );
    session
}

fn leader_text(session: &Session) -> String {
    leader_text_of(session, SCIENTIST)
}

pub fn leader_text_of(session: &Session, leader: u32) -> String {
    let addr = EntityAddr::new(EntityKind::Leader, leader);
    get_entity_source(session.doc(), addr)
        .expect("the leader")
        .text
}

fn move_to(session: &mut Session, date: &str) {
    let date = date.parse().expect("a date");
    session.apply(Op::SetDate { date }).expect("move the date");
}

/// In 4.6.2 a leader stored as 34 on 2200.01.01 with 3600 frozen days reads 25 on 2201.12.28,
/// which counts the ten years back from two short ones: a part of a year rounds down.
#[test]
fn days_in_which_a_leader_did_not_age_are_not_counted() {
    for (today, days, expected) in [
        ("2201.12.28", 3600, 25),
        ("2202.01.01", 3600, 26),
        ("2200.01.01", 3600, 24),
        ("2200.01.01", 1, 33),
        ("2210.01.01", 3600, 34),
        ("2210.12.30", 3600, 34),
        ("2211.01.01", 3600, 35),
        ("2211.01.01", 3601, 34),
    ] {
        // Built as at `today`, since moving the date moves the leader's too.
        let session = common::open_edited_sample(common::SAMPLE, |gamestate, meta| {
            *gamestate = String::from_utf8(current(&frozen(34, "2200.01.01", days))).unwrap();
            *meta = meta.replacen("2206.11.16", today, 1);
        });
        assert_eq!(
            read(&session, SCIENTIST).age,
            expected,
            "{today}, {days} days"
        );
    }
}

#[test]
fn a_frozen_leader_becomes_the_age_asked_for_and_keeps_its_frozen_days() {
    for (what, days, asked, same_op) in [
        ("fewer than have passed", 720, 60, true),
        ("fewer, and young", 720, 2, false),
        ("part of a year", 100, 3, false),
        ("more than have passed", 7200, 60, true),
        ("more, and young", 7200, 0, true),
        ("more, by part of a year", 7201, 0, true),
        ("just the years that count", 720, 4, true),
    ] {
        let mut session = frozen(80, "2200.01.01", days);
        let was = read(&session, SCIENTIST).age;
        let op = age(SCIENTIST, asked);
        let result = session.apply(op.clone()).expect(what);
        assert_eq!(read(&session, SCIENTIST).age, asked, "{what}");
        let text = leader_text(&session);
        assert!(text.contains(&format!("days_frozen={days}\n")), "{what}");
        if same_op {
            assert!(text.contains("date=\t\t\"2200.01.01\""), "{what}: {text}");
            assert_eq!(result.inverse, age(SCIENTIST, was), "{what}");
        }
        for date in ["2206.11.17", "2300.05.05", "2199.01.01"] {
            move_to(&mut session, date);
            assert_eq!(read(&session, SCIENTIST).age, asked, "{what} on {date}");
        }
        for _ in 0..3 {
            session.undo().expect("undo").expect("a move to undo");
        }
        undone_by_inverse(session, &op, result.inverse, same_op, what);
    }
}

/// Year 0's first day means "never" to `SetDate`, which would leave a birthday there behind.
#[test]
fn a_birthday_is_never_a_date_that_means_never() {
    for (days, asked) in [(0, 2206), (720, 2204)] {
        let mut session = frozen(9, "-9.01.01", days);
        move_to(&mut session, "2206.01.01");
        session.apply(age(SCIENTIST, asked)).expect("a birthday");
        let text = leader_text(&session);
        assert!(text.contains("date=\t\t\"-1.12.30\""), "{text}");
        assert_eq!(read(&session, SCIENTIST).age, asked);
        move_to(&mut session, "2300.06.06");
        assert_eq!(read(&session, SCIENTIST).age, asked);
    }
}

/// The game keeps both numbers in 32 bits with a sign.
#[test]
fn a_number_the_game_cannot_hold_is_refused() {
    let most = i32::MAX as u32;
    let too_big: fn(&OpError) -> bool = |e| matches!(e, OpError::InvalidText { .. });
    let mut session = open();
    for op in [level(SCIENTIST, most + 1), age(SCIENTIST, most + 1)] {
        let error = session.apply(op.clone()).unwrap_err();
        assert!(too_big(&error), "{op:?}: {error:?}");
    }
    session.apply(level(SCIENTIST, most)).expect("the most");
    session.apply(age(SCIENTIST, most)).expect("the most");
    // Twenty frozen years make the age stored greater than the one asked for.
    let mut session = frozen(80, "2200.01.01", 7200);
    let error = session.apply(age(SCIENTIST, most)).unwrap_err();
    assert!(too_big(&error), "{error:?}");
}

#[test]
fn a_name_is_written_as_typed_wherever_the_leader_has_it() {
    for (session, ruler, snapshot) in [
        (open(), RULER_4_4, "renamed_4_4"),
        (open_4_5(), RULER_4_5, "renamed_4_5"),
        (open_4_6(), RULER_4_6, "renamed_4_6"),
    ] {
        let name = "Ada Lovelace";
        let renamed = change(session, rename(ruler, name), ruler, false, snapshot);
        assert_eq!(renamed.name.key, name);
        assert!(renamed.name.literal && renamed.name.variables.is_empty());
    }
    // One with no design, whose name has two parts.
    let renamed = change(
        open(),
        rename(SCIENTIST, "Grace"),
        SCIENTIST,
        false,
        "renamed_without_design",
    );
    assert_eq!(renamed.name.key, "Grace");

    let mut session = open_4_6();
    session.apply(rename(RULER_4_6, "Ada")).expect("rename");
    let ada = current(&session);
    let result = session.apply(rename(RULER_4_6, "Grace")).expect("again");
    assert_eq!(result.inverse, rename(RULER_4_6, "Ada"));
    session
        .apply(rename(RULER_4_6, "Ada"))
        .expect("back to Ada");
    assert!(holds(&session, &ada));
}

#[test]
fn a_description_names_the_leader_as_the_install_does() {
    let mut session = open_4_6();
    let described =
        |session: &Session, op: Op| session.describe_op(&op).expect("a description").to_string();
    assert_eq!(
        described(&session, level(RULER_4_6, 5)),
        "Raised leader #318767134 from level 1 to 5"
    );
    session.set_names(LocalisedNames::new(|key| {
        (key == "HUM1_CHR_Karba").then(|| "Karba".to_owned())
    }));
    assert_eq!(
        described(&session, level(RULER_4_6, 5)),
        "Raised Karba #318767134 from level 1 to 5"
    );
    assert_eq!(
        described(&session, age(RULER_4_6, 60)),
        "Set the age of Karba #318767134 from 35 to 60"
    );
    assert_eq!(
        described(&session, rename(RULER_4_6, "Ada")),
        "Renamed Karba #318767134 to Ada"
    );
}

#[test]
fn an_edit_reports_the_leader_and_its_country() {
    let mut session = open();
    let result = session.apply(level(SCIENTIST, 4)).expect("raise");
    let report = session.edit_result(result);
    assert_eq!(
        report.touched_entities,
        [
            EntityAddr::new(EntityKind::Country, PLAYER),
            EntityAddr::new(EntityKind::Leader, SCIENTIST),
        ]
    );
    let source = get_entity_source(
        session.doc(),
        EntityAddr::new(EntityKind::Leader, SCIENTIST),
    )
    .expect("the leader's text");
    assert!(source.text.contains("\n\t\tlevel=4\n"), "{}", source.text);
}

#[test]
fn undo_and_redo_keep_the_bytes() {
    let mut session = open();
    let edits = [
        level(RULER_4_4, 1),
        age(RULER_4_4, 2),
        rename(RULER_4_4, "Ada"),
        level(CANDIDATE, 7),
    ];
    for op in edits.clone() {
        session.apply(op).expect("apply");
    }
    let edited = current(&session);
    for _ in &edits {
        session.undo().expect("undo").expect("an op to undo");
    }
    assert!(holds(&session, session.doc().original()));
    assert!(!session.is_dirty());
    for _ in &edits {
        session.redo().expect("redo").expect("an op to redo");
    }
    assert!(holds(&session, &edited));
}

/// The value of the scientist's `full_names`.
const TWO_PART_NAME: &str = "{\n\t\t\t\tkey=\"%LEADER_2%\"\n\t\t\t\tvariables=\n\t\t\t\t{\n\t\t\t\t\t\n\t\t\t\t\t{\n\t\t\t\t\t\tkey=\"1\"\n\t\t\t\t\t\tvalue=\n\t\t\t\t\t\t{\n\t\t\t\t\t\t\tkey=\"HUMAN1_CHR_Guo\"\n\t\t\t\t\t\t}\n\t\t\t\t\t}\n \n\t\t\t\t\t{\n\t\t\t\t\t\tkey=\"2\"\n\t\t\t\t\t\tvalue=\n\t\t\t\t\t\t{\n\t\t\t\t\t\t\tkey=\"HUMAN1_CHR_Ouyang\"\n\t\t\t\t\t\t}\n\t\t\t\t\t}\n \n\t\t\t\t}\n\t\t\t}";

/// The 4.4 sample with the scientist's `from` line rewritten as `to`, as another tool might.
pub fn rewritten(from: &str, to: &str) -> Session {
    rewritten_with(|leader| leader.replacen(from, to, 1))
}

/// The 4.4 sample with the scientist's text as `edit` makes it.
pub fn rewritten_with(edit: impl FnOnce(&str) -> String) -> Session {
    common::open_edited(|gamestate| {
        let start = gamestate
            .find(&format!("\n\t{SCIENTIST}=\n"))
            .expect("the scientist");
        let end = start + gamestate[start..].find("\n\t}\n").expect("its end");
        let leader = edit(&gamestate[start..end]);
        assert_ne!(leader, gamestate[start..end], "the edit changes nothing");
        gamestate.replace_range(start..end, &leader);
    })
}

#[test]
fn an_inverse_is_the_same_op_only_where_that_writes_the_old_bytes() {
    let experience = "\t\texperience=723\n";
    for (what, from, to, op, same_op) in [
        ("no experience", experience, "", level(SCIENTIST, 5), true),
        ("none to lose", experience, "", level(SCIENTIST, 1), true),
        (
            "a padded level",
            "level=2",
            "level=02",
            level(SCIENTIST, 5),
            false,
        ),
        (
            "a padded age",
            "age=31",
            "age=031",
            age(SCIENTIST, 50),
            false,
        ),
        (
            "a date after today",
            "\"2200.01.01\"",
            "\"2300.01.01\"",
            age(SCIENTIST, 50),
            false,
        ),
        (
            "a birthday kept",
            "\"2200.01.01\"",
            "\"2150.01.01\"",
            age(SCIENTIST, 90),
            true,
        ),
        (
            "a name with a quote",
            TWO_PART_NAME,
            "{ key=\"Ada \\\"Countess\\\" Lovelace\" literal=yes }",
            rename(SCIENTIST, "Grace"),
            false,
        ),
        (
            "an empty name",
            TWO_PART_NAME,
            "{ key=\"\" literal=yes }",
            rename(SCIENTIST, "Grace"),
            false,
        ),
        (
            "a typed name",
            TWO_PART_NAME,
            "{ key=\"Ada\" literal=yes }",
            rename(SCIENTIST, "Grace"),
            true,
        ),
    ] {
        let mut session = rewritten(from, to);
        let result = session
            .apply(op.clone())
            .unwrap_or_else(|e| panic!("{what}: {e}"));
        undone_by_inverse(session, &op, result.inverse, same_op, what);
    }

    // The sample's experience would call for the whole leader by itself.
    let mut session = rewritten_with(|leader| {
        leader
            .replacen(experience, "", 1)
            .replacen("level=2", "level=0", 1)
    });
    let op = level(SCIENTIST, 5);
    let result = session.apply(op.clone()).expect("raise from 0");
    undone_by_inverse(session, &op, result.inverse, false, "a level of 0");
}

#[test]
fn an_edit_that_changes_nothing_or_cannot_be_written_is_refused() {
    let unknown: fn(&OpError) -> bool = |e| {
        matches!(
            e,
            OpError::UnknownEntity {
                table: SavedTable::Leader,
                ..
            }
        )
    };
    let unchanged: fn(&OpError) -> bool = |e| matches!(e, OpError::Unchanged(_));
    let cases: [Refused<Op>; 11] = [
        (level(SCIENTIST, 0), |e| {
            matches!(e, OpError::ZeroLeaderLevel)
        }),
        (level(SCIENTIST, 2), unchanged),
        (age(SCIENTIST, 37), unchanged),
        (level(999_999, 3), unknown),
        (age(999_999, 3), unknown),
        (rename(999_999, "Ada"), unknown),
        (level(DEAD, 3), unknown),
        (age(DEAD, 3), unknown),
        (rename(DEAD, "Ada"), unknown),
        (rename(SCIENTIST, ""), |e| {
            matches!(e, OpError::EmptyText { .. })
        }),
        (rename(SCIENTIST, "Ada\nLovelace"), |e| {
            matches!(e, OpError::InvalidText { .. })
        }),
    ];
    let mut session = open();
    for (op, expected) in cases {
        let error = session.apply(op.clone()).unwrap_err();
        assert!(expected(&error), "{op:?}: {error:?}");
    }
    assert!(!session.doc().is_dirty());

    session.apply(rename(SCIENTIST, "Ada")).expect("rename");
    let error = session.apply(rename(SCIENTIST, "Ada")).unwrap_err();
    assert!(unchanged(&error), "{error:?}");

    let mut died = rewritten("\t\tage=", "\t\tdeath_date=\t\t\"2206.01.01\"\n\t\tage=");
    let error = died.apply(level(SCIENTIST, 5)).unwrap_err();
    assert!(unknown(&error), "{error:?}");
}

#[test]
fn a_3_4_name_is_refused() {
    let mut session = open_3_4();
    let error = session.apply(rename(RULER_3_4, "Ada")).unwrap_err();
    assert!(matches!(error, OpError::VersionTooOld(_)), "{error:?}");
    assert!(!session.doc().is_dirty());
}
