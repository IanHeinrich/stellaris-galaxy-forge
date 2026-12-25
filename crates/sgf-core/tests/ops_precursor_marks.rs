//! What `AddPrecursor` sets on its planet beside the start, the survey and the
//! `prevent_anomaly` bit, on the 4.6 sample: a removal takes back what an add of the session
//! set, whatever was undone and redone between, and leaves what another start still needs,
//! what another edit surveyed and what the file held when it was opened.

use sgf_core::entity::EntityKind;
use sgf_core::message::Message;
use sgf_core::ops::{Op, PrecursorStart};
use sgf_core::session::Session;

use crate::common;
use common::examples::precursors::{
    adakkaria_start, add_on, baol_start, jinxon_start, remove_on, zroni_start,
};
use common::line_diff::line_diff;
use common::{entity_text, open_4_6, reopened, text};

/// A barren planet with no flags, site, anomaly, `binary_flags` or `surveyed_by`.
const PLANET: u32 = 62;
const OTHER_EMPIRE: u32 = 1;

/// A precursor's region flag, its name and the start its intro leaves.
type Start = (&'static str, &'static str, fn() -> PrecursorStart);

const BAOL: Start = ("precursor_baol_1", "Baol", baol_start);
const ZRONI: Start = ("precursor_zroni_1", "Zroni", zroni_start);
const JINXON: Start = ("precursor_inetian", "Jinxon", jinxon_start);
const ADAKKARIA: Start = ("precursor_adakkaria", "adAkkaria", adakkaria_start);

fn add(country: u32, (key, name, start): Start) -> Op {
    add_on(country, key, name, start(), Some(PLANET))
}

/// The removal as the app sends it, which names no planet.
fn remove(country: u32, (key, name, start): Start) -> Op {
    remove_on(country, key, name, start(), None)
}

fn survey(country: u32, surveyed: bool) -> Op {
    Op::SetSurveyed {
        country,
        body: PLANET,
        surveyed,
        marks: None,
    }
}

/// The 4.6 sample with `ops` applied.
fn after(ops: impl IntoIterator<Item = Op>) -> Session {
    let mut session = open_4_6();
    apply(&mut session, ops);
    session
}

fn apply(session: &mut Session, ops: impl IntoIterator<Item = Op>) {
    for op in ops {
        let sent = format!("{op:?}");
        (session.apply(op)).unwrap_or_else(|e| panic!("{sent}: {e}"));
    }
}

fn undo(session: &mut Session, edits: usize) {
    for _ in 0..edits {
        session.undo().expect("undo").expect("an edit");
    }
}

/// Assert that `session` holds what `expected` does.
#[track_caller]
fn assert_same(session: &Session, expected: &Session, what: &str) {
    let (held, wanted) = (text(session), text(expected));
    let diff = || line_diff(&wanted, &held, ("wanted", "held"));
    assert!(held == wanted, "{what}: {}", diff());
}

#[test]
fn a_removal_leaves_the_save_as_the_add_found_it() {
    let opened = open_4_6();
    for start in [BAOL, ZRONI, JINXON, ADAKKARIA] {
        let name = start.1;
        let mut session = after([add(0, start)]);
        let added = session.clone();
        apply(&mut session, [remove(0, start)]);
        assert_same(&session, &opened, name);

        undo(&mut session, 1);
        assert_same(&session, &added, name);
        session.redo().expect("redo").expect("the removal");
        assert_same(&session, &opened, name);
        undo(&mut session, 2);
        session.redo().expect("redo").expect("the add");
        apply(&mut session, [remove(0, start)]);
        assert_same(&session, &opened, name);
    }
}

/// The second add finds the planet surveyed by the player and sets nothing; undone, the
/// first add's marks are the ones a removal takes back again.
#[test]
fn an_add_undone_leaves_the_marks_of_the_one_before_it() {
    for start in [BAOL, ZRONI, JINXON, ADAKKARIA] {
        let mut session = after([add(0, start), remove(0, start), survey(0, true)]);
        let surveyed = session.clone();
        apply(&mut session, [add(0, start), remove(0, start)]);
        assert_same(&session, &surveyed, start.1);

        // Back to the first add.
        undo(&mut session, 4);
        apply(&mut session, [remove(0, start)]);
        assert_same(&session, &open_4_6(), start.1);
    }
}

/// The marks are as they were after a batch that is refused at its second edit.
#[test]
fn a_refused_batch_leaves_the_marks_alone() {
    for start in [BAOL, ZRONI, JINXON, ADAKKARIA] {
        let mut session = after([add(0, start)]);
        let batch = Op::Batch {
            description: Message::text("Twice"),
            ops: vec![remove(0, start), remove(0, start)],
        };
        session.apply(batch).expect_err("the second removal");
        apply(&mut session, [remove(0, start)]);
        assert_same(&session, &open_4_6(), start.1);
    }
}

/// The marks go with the last start that needs them: with the first gone, the save is as the
/// second alone leaves it.
#[test]
fn a_mark_two_starts_need_goes_with_the_second() {
    for (one, other) in [
        ((0, BAOL), (0, JINXON)),
        ((0, ZRONI), (0, ADAKKARIA)),
        ((0, BAOL), (OTHER_EMPIRE, JINXON)),
        ((0, ZRONI), (OTHER_EMPIRE, ADAKKARIA)),
    ] {
        for ((a, first), (b, second)) in [(one, other), (other, one)] {
            let what = format!("{} of {a} before {} of {b}", first.1, second.1);
            let mut session = after([add(a, first), add(b, second), remove(a, first)]);
            assert_same(&session, &after([add(b, second)]), &what);
            apply(&mut session, [remove(b, second)]);
            assert_same(&session, &open_4_6(), &what);

            let mut session = after([add(a, first), add(b, second), remove(b, second)]);
            assert_same(&session, &after([add(a, first)]), &what);
            apply(&mut session, [remove(a, first)]);
            assert_same(&session, &open_4_6(), &what);
        }
    }
}

#[test]
fn a_survey_the_player_made_stays() {
    let surveyed = after([survey(0, true)]);
    for start in [BAOL, ZRONI, JINXON, ADAKKARIA] {
        let mut before = surveyed.clone();
        apply(&mut before, [add(0, start), remove(0, start)]);
        assert_same(&before, &surveyed, start.1);

        let again = [survey(0, false), survey(0, true)];
        let mut since = after([add(0, start)]);
        apply(&mut since, again);
        apply(&mut since, [remove(0, start)]);
        assert_same(&since, &surveyed, start.1);

        let since = after([add(0, start), survey(OTHER_EMPIRE, true), remove(0, start)]);
        let other = after([survey(OTHER_EMPIRE, true)]);
        let country = |session| entity_text(session, EntityKind::Country, OTHER_EMPIRE);
        assert_eq!(country(&since), country(&other), "{}", start.1);
    }
}

/// Nobody can tell whether the intro or an earlier survey marked the planet of a start the
/// file holds.
#[test]
fn a_start_the_file_held_leaves_its_marks() {
    let mut left = String::new();
    let opened = text(&open_4_6());
    for start in [BAOL, ZRONI, JINXON, ADAKKARIA] {
        let mut held = reopened(&mut after([add(0, start)]));
        apply(&mut held, [remove(0, start)]);
        let diff = line_diff(&opened, &text(&held), ("never held", "removed"));
        left += &format!("{}\n{diff}\n", start.1);
    }
    common::snapshot("a_removal_leaves", &left);
}
