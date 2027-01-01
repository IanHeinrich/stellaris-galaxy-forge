//! A leader's rarity and immortality on the sample saves: the lines each change writes, the
//! leader's view, and undo.

use sgf_core::ops::{Op, OpError};

use crate::common;
use crate::ops_leader::{
    DEAD, RULER_3_4, RULER_4_5, RULER_4_6, SCIENTIST, change, leader_text_of, read, rewritten,
};
use common::{Refused, holds, open, open_3_4, open_4_5, open_4_6};

const LEGENDARY: &str = "leader_tier_legendary";
const ORDINARY: &str = "leader_tier_default";

fn tier(leader: u32, tier: &str) -> Op {
    Op::SetLeaderTier {
        leader,
        tier: tier.to_owned(),
    }
}

fn immortal(leader: u32, immortal: bool) -> Op {
    Op::SetLeaderImmortal { leader, immortal }
}

#[test]
fn a_leader_of_another_rarity_keeps_the_rest() {
    for (session, leader, snapshot) in [
        (open(), SCIENTIST, "legendary_4_4"),
        (open_4_5(), RULER_4_5, "legendary_4_5"),
        (open_4_6(), RULER_4_6, "legendary_4_6"),
    ] {
        let edited = change(session, tier(leader, LEGENDARY), leader, snapshot);
        assert_eq!(edited.tier.as_deref(), Some(LEGENDARY), "{snapshot}");
        assert!(!edited.immortal, "{snapshot}");
    }
}

#[test]
fn an_immortal_leader_has_the_flags_the_game_writes() {
    // In 4.6.2 `set_immortal = yes` wrote 450 for a leader without the line, and `no` took it out.
    for (session, leader, snapshot) in [
        (open(), SCIENTIST, "immortal_4_4"),
        (open_4_5(), RULER_4_5, "immortal_4_5"),
        (open_4_6(), RULER_4_6, "immortal_4_6"),
    ] {
        let edited = change(session, immortal(leader, true), leader, snapshot);
        assert!(edited.immortal, "{snapshot}");
    }
    let mut session = open();
    session.apply(immortal(SCIENTIST, true)).expect("immortal");
    assert!(leader_text_of(&session, SCIENTIST).contains("\n\t\tleader_flags=450\n"));
    session.apply(immortal(SCIENTIST, false)).expect("mortal");
    assert!(holds(&session, session.doc().original()));
}

#[test]
fn the_other_flags_stay() {
    for (had, on, off) in [(835, 835, 833), (1472, 1474, 1472), (449, 451, 449)] {
        let mut session = rewritten("\t\tdate=", &format!("\t\tleader_flags={had}\n\t\tdate="));
        let was = read(&session, SCIENTIST).immortal;
        assert_eq!(was, had == on, "{had}");
        session.apply(immortal(SCIENTIST, !was)).expect("turned");
        let now = if was { off } else { on };
        let text = leader_text_of(&session, SCIENTIST);
        assert!(
            text.contains(&format!("\n\t\tleader_flags={now}\n")),
            "{text}"
        );
        session
            .apply(immortal(SCIENTIST, was))
            .expect("turned back");
        assert!(holds(&session, session.doc().original()), "{had}");
    }
}

#[test]
fn a_change_is_told_in_the_players_words() {
    let mut session = open();
    for (op, told) in [
        (
            tier(SCIENTIST, LEGENDARY),
            "Made leader #687865873 legendary",
        ),
        (
            tier(SCIENTIST, "leader_tier_renowned"),
            "Made leader #687865873 renowned",
        ),
        (
            tier(SCIENTIST, "leader_tier_of_a_mod"),
            "Changed the rarity of leader #687865873",
        ),
        (
            tier(SCIENTIST, ORDINARY),
            "Made leader #687865873 an ordinary leader",
        ),
        (immortal(SCIENTIST, true), "Made leader #687865873 immortal"),
        (immortal(SCIENTIST, false), "Made leader #687865873 mortal"),
    ] {
        let said = session.describe_op(&op).expect("a description");
        assert_eq!(said.to_string(), told);
        session.apply(op).expect("the edit");
    }
}

#[test]
fn an_edit_that_changes_nothing_or_cannot_be_written_is_refused() {
    let unknown: fn(&OpError) -> bool = |e| matches!(e, OpError::UnknownEntity { .. });
    let unchanged: fn(&OpError) -> bool = |e| matches!(e, OpError::Unchanged(_));
    let cases: [Refused<Op>; 8] = [
        (tier(SCIENTIST, ORDINARY), unchanged),
        (immortal(SCIENTIST, false), unchanged),
        (tier(999_999, LEGENDARY), unknown),
        (immortal(999_999, true), unknown),
        (tier(DEAD, LEGENDARY), unknown),
        (immortal(DEAD, true), unknown),
        (tier(SCIENTIST, ""), |e| {
            matches!(e, OpError::EmptyText { .. })
        }),
        (tier(SCIENTIST, "a\"tier"), |e| {
            matches!(e, OpError::InvalidText { .. })
        }),
    ];
    let mut session = open();
    for (op, expected) in cases {
        let error = session.apply(op.clone()).unwrap_err();
        assert!(expected(&error), "{op:?}: {error:?}");
    }
    assert!(!session.doc().is_dirty());

    let mut session = open_3_4();
    for op in [tier(RULER_3_4, LEGENDARY), immortal(RULER_3_4, true)] {
        let error = session.apply(op).unwrap_err();
        assert!(matches!(error, OpError::VersionTooOld(_)), "{error:?}");
    }
}
