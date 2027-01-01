//! An empire's relics on the sample saves: added, removed and given to another empire, read back from
//! the edited bytes, and undone to the original ones.

use sgf_core::document::Document;
use sgf_core::entity::get_relics;
use sgf_core::ops::{Op, OpError};
use sgf_core::session::Session;

use crate::common;
use common::diff::{consistent_step, plain_report};
use common::{current, open, open_3_4, open_4_6};

const PLAYER: u32 = 0;
const TROPHY: &str = "r_dragon_trophy";
const TEAR: &str = "r_celestial_tear";

fn add(country: u32, relic: &str) -> Op {
    Op::AddRelic {
        country,
        relic: relic.to_owned(),
    }
}

fn remove(country: u32, relic: &str) -> Op {
    Op::RemoveRelic {
        country,
        relic: relic.to_owned(),
    }
}

fn give(relic: &str, from: u32, to: u32) -> Op {
    Op::MoveRelic {
        relic: relic.to_owned(),
        from,
        to,
    }
}

/// Each empire with its relics, the same from a reload of the edited bytes.
fn held(session: &Session) -> Vec<(u32, Vec<String>)> {
    let read = |doc: &Document| -> Vec<(u32, Vec<String>)> {
        let found = get_relics(doc).expect("the relics");
        (found.into_iter().map(|each| (each.country, each.relics))).collect()
    };
    let reloaded = Document::from_bytes(current(session), session.doc().meta().to_vec())
        .expect("index the edit");
    let now = read(session.doc());
    assert_eq!(read(&reloaded), now);
    now
}

fn names(relics: &[&str]) -> Vec<String> {
    relics.iter().map(|&relic| relic.to_owned()).collect()
}

#[test]
fn a_first_relic_goes_where_the_game_keeps_them() {
    for (mut session, snapshot) in [(open_4_6(), "first"), (open_3_4(), "first_3_4")] {
        let result = consistent_step(&mut session, snapshot, add(PLAYER, TROPHY));
        common::snapshot(snapshot, &plain_report(&session, &result));
        assert_eq!(held(&session), [(PLAYER, names(&[TROPHY]))]);
    }
}

#[test]
fn a_relic_moves_to_another_empire_and_back_out_of_the_save() {
    let mut session = open();
    let original = current(&session);
    session.apply(add(PLAYER, TROPHY)).expect("the first");
    session.apply(add(PLAYER, TEAR)).expect("the second");
    assert_eq!(held(&session), [(PLAYER, names(&[TROPHY, TEAR]))]);

    consistent_step(&mut session, "moved", give(TROPHY, PLAYER, 1));
    assert_eq!(
        held(&session),
        [(PLAYER, names(&[TEAR])), (1, names(&[TROPHY]))]
    );
    session.apply(remove(1, TROPHY)).expect("the trophy goes");
    session.apply(remove(PLAYER, TEAR)).expect("the tear goes");
    assert_eq!(held(&session), []);
    assert_eq!(current(&session), original, "no empty list is left");
}

#[test]
fn a_relic_it_has_or_lacks_and_a_country_without_research_are_refused() {
    let mut session = open();
    session.apply(add(PLAYER, TROPHY)).expect("the first");
    session.apply(add(1, TROPHY)).expect("one each");
    let before = current(&session);
    for op in [
        add(PLAYER, TROPHY),
        add(PLAYER, "r dragon"),
        add(PLAYER, ""),
        add(999_999, TROPHY),
        remove(PLAYER, TEAR),
        give(TEAR, PLAYER, 1),
        give(TROPHY, PLAYER, PLAYER),
        give(TROPHY, PLAYER, 1),
        give(TROPHY, 999_999, 1),
    ] {
        let refused: Result<_, OpError> = session.apply(op.clone());
        assert!(refused.is_err(), "{op:?}");
        assert_eq!(current(&session), before, "{op:?}");
    }
}
