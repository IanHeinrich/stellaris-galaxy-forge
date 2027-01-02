//! `DeleteWar` and `RemoveFromWar`, on the 4.4 sample with a war written into it and on a late save
//! in the middle of one.

use sgf_core::entity::get_diplomacy;
use sgf_core::ops::{FlagHolder, Op, WarFlags};
use sgf_core::session::Session;
use sgf_core::views::diplomacy::{Diplomacy, Truce};

use crate::common::diff::{consistent_step, plain_report};
use crate::common::examples::empires::save_with_war;
use crate::common::{self, SAMPLE_4_5_LATE, current};

/// The war of the late save, the leader of its attackers and an ally of the other side.
const WAR: u32 = 67_108_865;
const LEADER: u32 = 16_777_219;
const ALLY: u32 = 16_777_225;

fn end(war: u32, truce: bool) -> Op {
    Op::DeleteWar {
        war,
        truce,
        flags: WarFlags::default(),
    }
}

fn leave(war: u32, country: u32, truce: bool) -> Op {
    Op::RemoveFromWar {
        war,
        country,
        truce,
    }
}

/// The pairs with a truce from a war, each once, and the day each began.
fn truces(found: &Diplomacy) -> Vec<(u32, u32, String)> {
    (found.relations.iter())
        .filter(|each| each.country < each.other)
        .filter_map(|each| match &each.truce {
            Some(Truce { since, kind }) if kind == "war" => {
                Some((each.country, each.other, since.expect("a date").to_string()))
            }
            _ => None,
        })
        .collect()
}

/// How many lists of wars name `war` alone.
fn named(session: &Session, war: u32) -> usize {
    let text = String::from_utf8_lossy(&current(session)).into_owned();
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    (lines.windows(3))
        .filter(|list| list[0] == "wars=" && list[2] == war.to_string())
        .count()
}

#[test]
fn a_war_ends_for_everyone_with_a_truce_for_each_pair_of_enemies() {
    let mut session = save_with_war();
    let result = consistent_step(&mut session, "ended", end(3, true));
    common::snapshot("ended_war", &plain_report(&session, &result));
    let found = get_diplomacy(session.doc());
    assert!(found.wars.is_empty());
    let pairs: Vec<_> = truces(&found).into_iter().map(|(a, b, _)| (a, b)).collect();
    assert_eq!(pairs, [(51, 52), (52, 16_777_223)]);

    let mut session = Session::open(SAMPLE_4_5_LATE).expect("open 4.5-late");
    let before = current(&session);
    assert_eq!(named(&session, WAR), 37);
    session.apply(end(WAR, true)).expect("end the war");
    let found = get_diplomacy(session.doc());
    assert!(found.wars.is_empty());
    let made = truces(&found);
    assert_eq!(made.len(), 7 * 2);
    assert!(
        made.iter().all(|(_, _, since)| since == "2420.10.07"),
        "{made:?}"
    );
    assert_eq!(named(&session, WAR), 0);
    let text = String::from_utf8_lossy(&current(&session)).into_owned();
    assert!(!text.contains("\n\t\twar_allies="));
    session.undo().expect("undo");
    assert_eq!(current(&session), before);

    session.apply(end(WAR, false)).expect("end it without one");
    assert!(truces(&get_diplomacy(session.doc())).is_empty());
}

#[test]
fn an_empire_leaves_a_war_that_goes_on() {
    let mut session = save_with_war();
    let result = consistent_step(&mut session, "left", leave(3, 51, true));
    common::snapshot("left_war", &plain_report(&session, &result));

    let mut session = Session::open(SAMPLE_4_5_LATE).expect("open 4.5-late");
    session.apply(leave(WAR, ALLY, true)).expect("leave");
    let found = get_diplomacy(session.doc());
    let [war] = &found.wars[..] else {
        panic!("one war goes on");
    };
    assert_eq!(war.attackers.members.len(), 7);
    let left: Vec<u32> = war
        .defenders
        .members
        .iter()
        .map(|each| each.country)
        .collect();
    assert_eq!(left, [16_777_221]);
    let made = truces(&found);
    assert_eq!(made.len(), 7);
    assert!(made.iter().all(|&(a, b, _)| a == ALLY || b == ALLY));
}

#[test]
fn a_leader_and_an_empire_that_is_not_in_the_war_cannot_leave_it() {
    let mut session = Session::open(SAMPLE_4_5_LATE).expect("open 4.5-late");
    let before = current(&session);
    for op in [
        leave(WAR, LEADER, true),
        leave(WAR, 999_999, false),
        leave(1, ALLY, false),
        end(1, true),
    ] {
        assert!(session.apply(op.clone()).is_err(), "{op:?}");
        assert_eq!(current(&session), before, "{op:?}");
    }
}

#[test]
fn the_flags_that_say_a_war_is_on_change_as_it_ends() {
    let change = Op::DeleteWar {
        war: 3,
        truce: false,
        flags: WarFlags {
            cleared: vec!["war_on".to_owned()],
            set: vec!["war_over".to_owned()],
        },
    };
    let flags = |session: &Session| -> Vec<String> {
        (session.graph().global_flags.iter())
            .map(|flag| flag.name.clone())
            .filter(|name| name.starts_with("war_o"))
            .collect()
    };
    // A galaxy that never had the one doesn't get the other.
    let mut session = save_with_war();
    session.apply(change.clone()).expect("end it");
    assert!(flags(&session).is_empty());
    session.undo().expect("undo");
    session
        .apply(Op::AddFlag {
            holder: FlagHolder::Galaxy,
            name: "war_on".to_owned(),
        })
        .expect("add it");
    consistent_step(&mut session, "flags", change);
    assert_eq!(flags(&session), ["war_over"]);
}

#[test]
fn those_the_leaver_called_in_stay_as_called_by_the_leader() {
    let text = String::from_utf8(current(&save_with_war())).expect("utf-8");
    // Country 0 joined the war because 51 did.
    let called = "call_type=alliance\n\t\t\t\tcountry=51\n\t\t\t\tcaller=16777223\n\t\t\t\tfleets_gone_mia=0\n\t\t\t}\n";
    let more = called
        .replace("country=51", "country=0")
        .replace("caller=16777223", "caller=51");
    let both = format!("{called} \n\t\t\t\n\t\t\t{{\n\t\t\t\t{more}");
    assert_eq!(text.matches(called).count(), 1);
    let meta = save_with_war().doc().original_meta().to_vec();
    let mut session = common::from_text(text.replace(called, &both), meta);
    session.apply(leave(3, 51, false)).expect("leave");
    let text = String::from_utf8(current(&session)).expect("utf-8");
    assert!(text.contains(&more.replace("caller=51", "caller=16777223")));
    assert!(!text.contains("caller=51\n"));
}
