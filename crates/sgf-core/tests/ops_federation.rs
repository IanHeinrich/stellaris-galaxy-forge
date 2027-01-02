//! `AddToFederation`, `RemoveFromFederation` and `SetFederationPresident`, on the 4.4 sample's one
//! federation and on a late save that has its own.

use sgf_core::entity::{EntityAddr, EntityKind, get_diplomacy};
use sgf_core::ops::Op;
use sgf_core::session::Session;
use sgf_core::views::diplomacy::{Federation, Pact};

use crate::common::diff::{consistent_step, plain_report};
use crate::common::examples::empires::{
    save_with_associate, save_with_fallen_member, save_with_war,
};
use crate::common::{self, SAMPLE, SAMPLE_4_6_LATE, current};

const PRESIDENT: u32 = 16_777_223;

fn join(federation: u32, country: u32) -> Op {
    Op::AddToFederation {
        federation,
        country,
    }
}

fn leave(federation: u32, country: u32) -> Op {
    Op::RemoveFromFederation {
        federation,
        country,
    }
}

fn lead(federation: u32, country: u32) -> Op {
    Op::SetFederationPresident {
        federation,
        country,
    }
}

fn federation(session: &Session) -> Federation {
    get_diplomacy(session.doc()).federations.swap_remove(0)
}

/// The empires `country` is allied with, as its side and as theirs have it.
fn allies(session: &Session, country: u32) -> [Vec<u32>; 2] {
    let relations = get_diplomacy(session.doc()).relations;
    let allied = || (relations.iter()).filter(|each| each.pacts.contains(&Pact::Alliance));
    [
        (allied().filter(|each| each.country == country))
            .map(|each| each.other)
            .collect(),
        (allied().filter(|each| each.other == country))
            .map(|each| each.country)
            .collect(),
    ]
}

#[test]
fn a_member_leaves_and_is_allied_with_nobody_in_it() {
    let mut session = Session::open(SAMPLE).expect("open the sample");
    assert_eq!(allies(&session, 52), [[51, PRESIDENT], [51, PRESIDENT]]);
    let result = consistent_step(&mut session, "left", leave(0, 52));
    common::snapshot("left_federation", &plain_report(&session, &result));
    assert_eq!(federation(&session).members, [PRESIDENT, 51]);
    assert_eq!(allies(&session, 52), [[], [] as [u32; 0]]);
    assert_eq!(allies(&session, 51), [[PRESIDENT], [PRESIDENT]]);
}

#[test]
fn an_associate_joins_and_is_one_no_more() {
    let mut session = save_with_associate();
    assert_eq!(federation(&session).associates, [52]);
    let result = consistent_step(&mut session, "joined", join(0, 52));
    common::snapshot("joined_federation", &plain_report(&session, &result));
    let found = federation(&session);
    assert_eq!(found.members, [PRESIDENT, 51, 52]);
    assert!(found.associates.is_empty());
    assert_eq!(allies(&session, 52), [[51, PRESIDENT], [51, PRESIDENT]]);
}

#[test]
fn another_member_becomes_president_and_the_last_one_can_then_leave() {
    let mut session = Session::open(SAMPLE).expect("open the sample");
    session.apply(leave(0, PRESIDENT)).expect_err("it leads");
    let result = consistent_step(&mut session, "president", lead(0, 51));
    common::snapshot("set_president", &plain_report(&session, &result));
    let touched = session.edit_result(result).touched_entities;
    for member in [PRESIDENT, 51, 52] {
        let country = EntityAddr::new(EntityKind::Country, member);
        assert!(touched.contains(&country), "the page of #{member} is stale");
    }
    assert_eq!(federation(&session).leader, Some(51));
    session
        .apply(leave(0, PRESIDENT))
        .expect("it leads no more");
    // Two are left, and a federation needs them both.
    session.apply(leave(0, 52)).expect_err("the last two");
}

#[test]
fn a_fallen_empire_stays_awake_or_not_and_can_lead() {
    for kind in ["fallen_empire", "awakened_fallen_empire"] {
        let mut session = save_with_fallen_member(kind);
        let before = current(&session);
        let refused = session.apply(leave(0, 52)).expect_err(kind);
        assert!(refused.to_string().contains("armies"), "{refused}");
        assert_eq!(current(&session), before, "{kind}");
        session.apply(leave(0, 51)).expect("an ordinary member");
        session.apply(lead(0, 52)).expect("it may lead");
    }
}

#[test]
fn what_the_game_could_not_have_is_refused() {
    let mut late = Session::open(SAMPLE_4_6_LATE).expect("open 4.6-late");
    let held = federation(&late);
    let fallen = (late.graph().countries.iter())
        .find(|country| country.country_type == "fallen_empire")
        .expect("a fallen empire")
        .id;
    let before = current(&late);
    for op in [
        join(held.id, held.members[1]),
        join(held.id, fallen),
        join(held.id, 999_999),
        join(999_999, 6),
        leave(held.id, fallen),
        leave(999_999, held.members[1]),
        lead(held.id, fallen),
        lead(held.id, held.leader.expect("a president")),
    ] {
        assert!(late.apply(op.clone()).is_err(), "{op:?}");
        assert_eq!(current(&late), before, "{op:?}");
    }
    // 52 is at war with the members it would join.
    let mut session = save_with_war();
    session.apply(leave(0, 52)).expect("leave");
    session.apply(join(0, 52)).expect_err("at war");
}
