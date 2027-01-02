//! `RemoveTruce` and `SetOverlord`, on the 4.4 sample with a truce and a subject written into it and
//! on a late save that has its own.

use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use sgf_core::entity::get_diplomacy;
use sgf_core::ops::{Op, OpError};
use sgf_core::session::Session;
use sgf_core::views::diplomacy::Subject;

use crate::common::diff::{consistent_step, plain_report};
use crate::common::examples::empires::save_with_subject;
use crate::common::{self, SAMPLE_4_6_LATE, current};

/// A subject of the late save, its overlord, and an empire it has met that is no subject.
const SUBJECT: u32 = 16_777_217;
const OVERLORD: u32 = 16_777_219;
const OTHER: u32 = 16_777_223;

/// The late save, opened once. A test leaves it as it found it.
fn late() -> MutexGuard<'static, Session> {
    static LATE: LazyLock<Mutex<Session>> =
        LazyLock::new(|| Mutex::new(Session::open(SAMPLE_4_6_LATE).expect("open 4.6-late")));
    LATE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn end(country: u32, other: u32) -> Op {
    Op::RemoveTruce { country, other }
}

fn give(subject: u32, overlord: Option<u32>) -> Op {
    Op::SetOverlord { subject, overlord }
}

fn bond(session: &Session, subject: u32) -> Option<Subject> {
    let subjects = get_diplomacy(session.doc()).subjects;
    subjects.into_iter().find(|each| each.subject == subject)
}

fn truces(session: &Session) -> Vec<(u32, u32)> {
    (get_diplomacy(session.doc()).relations.iter())
        .filter(|each| each.truce.is_some())
        .map(|each| (each.country, each.other))
        .collect()
}

#[test]
fn a_truce_ends_for_both_and_no_other_does() {
    let mut session = save_with_subject();
    assert_eq!(truces(&session), [(51, 52), (52, 51)]);
    let result = consistent_step(&mut session, "ended", end(51, 52));
    common::snapshot("ended_truce", &plain_report(&session, &result));
    assert_eq!(truces(&session), []);

    let mut session = late();
    let before = truces(&session);
    session.apply(end(SUBJECT, 6)).expect("end the truce");
    let gone = [(6, SUBJECT), (SUBJECT, 6)];
    let left: Vec<_> = (before.into_iter())
        .filter(|pair| !gone.contains(pair))
        .collect();
    assert_eq!(truces(&session), left);
    session.undo().expect("undo");
}

#[test]
fn a_subject_goes_to_another_overlord_under_its_terms() {
    let mut session = save_with_subject();
    let result = consistent_step(&mut session, "moved", give(51, Some(52)));
    common::snapshot("moved_subject", &plain_report(&session, &result));

    let mut session = late();
    let before = bond(&session, SUBJECT).expect("a subject");
    assert_eq!(before.overlord, OVERLORD);
    session
        .apply(give(SUBJECT, Some(OTHER)))
        .expect("give it away");
    let after = Subject {
        overlord: OTHER,
        ..before
    };
    assert_eq!(bond(&session, SUBJECT), Some(after));
    session.undo().expect("undo");
}

#[test]
fn a_freed_subject_keeps_its_federation() {
    let mut session = save_with_subject();
    let result = consistent_step(&mut session, "freed", give(51, None));
    common::snapshot("freed_subject", &plain_report(&session, &result));
    let found = get_diplomacy(session.doc());
    assert!(found.subjects.is_empty());
    assert!(found.federations[0].members.contains(&51));
}

#[test]
fn what_the_game_could_not_have_is_refused() {
    let mut session = late();
    let before = current(&session);
    let fallen = (session.graph().countries.iter())
        .find(|country| country.country_type == "fallen_empire")
        .expect("a fallen empire")
        .id;
    for op in [
        end(SUBJECT, OVERLORD),
        end(SUBJECT, SUBJECT),
        end(SUBJECT, 999_999),
        give(SUBJECT, Some(OVERLORD)),
        give(SUBJECT, Some(SUBJECT)),
        // A subject itself.
        give(SUBJECT, Some(14)),
        give(SUBJECT, Some(fallen)),
        give(SUBJECT, Some(999_999)),
        give(OTHER, None),
        give(OTHER, Some(OVERLORD)),
    ] {
        let refused: Result<_, OpError> = session.apply(op.clone());
        assert!(refused.is_err(), "{op:?}");
        assert_eq!(current(&session), before, "{op:?}");
    }
}
