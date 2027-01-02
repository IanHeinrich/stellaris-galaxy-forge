//! `AddWarInHeaven`, on the saves that differ in which fallen empires they have: ordinary ones and
//! a machine empire in 4.4, two ordinary in 4.6, and one awake hive and a machine empire in 4.5.

use sgf_core::entity::{HEAVEN, get_war_in_heaven};
use sgf_core::ops::{FlagHolder, Op};
use sgf_core::session::Session;
use sgf_core::views::heaven::{FallenKind, HeavenStage, WarInHeaven};

use crate::common::diff::{consistent_step, plain_report};
use crate::common::{self, SAMPLE, SAMPLE_4_5_LATE, SAMPLE_4_6_LATE, current};

/// Of the 4.4 sample.
const MACHINE: u32 = 15;
const ORDINARY: u32 = 16;
const OTHER: u32 = 16_777_230;

fn start(first: u32, rival: u32) -> Op {
    Op::AddWarInHeaven { first, rival }
}

fn heaven(session: &Session) -> WarInHeaven {
    get_war_in_heaven(session.doc(), session.graph())
}

fn countries<'a>(
    powers: impl Iterator<Item = &'a sgf_core::views::heaven::FallenPower>,
) -> Vec<u32> {
    powers.map(|power| power.country).collect()
}

fn refusal(session: &mut Session, op: Op) -> String {
    let before = current(session);
    let why = session.apply(op).expect_err("refused").to_string();
    assert_eq!(current(session), before);
    why
}

#[test]
fn an_ordinary_one_wakes_first_and_its_rival_declares_the_war() {
    let mut session = Session::open(SAMPLE).expect("open the sample");
    let result = consistent_step(&mut session, "heaven", start(ORDINARY, OTHER));
    common::snapshot("war_in_heaven", &plain_report(&session, &result));
    let found = heaven(&session);
    assert_eq!(found.stage, HeavenStage::Coming);
    refusal(&mut session, start(ORDINARY, OTHER));
}

#[test]
fn a_machine_empire_wakes_first_by_its_own_event_or_not_at_all() {
    let mut session = Session::open(SAMPLE).expect("open the sample");
    let found = heaven(&session);
    assert_eq!(
        countries(
            found
                .fallen
                .iter()
                .filter(|it| it.kind == FallenKind::Machine)
        ),
        [MACHINE]
    );
    assert_eq!(countries(found.firsts()), [MACHINE, ORDINARY, OTHER]);
    assert_eq!(countries(found.rivals(ORDINARY)), [OTHER]);
    refusal(&mut session, start(ORDINARY, MACHINE));
    let result = consistent_step(&mut session, "heaven", start(MACHINE, ORDINARY));
    common::snapshot("war_in_heaven_machine", &plain_report(&session, &result));
}

#[test]
fn one_that_is_awake_is_the_first_and_only_its_rival_wakes() {
    // No sample has an awake one and another that can be its rival, so the event of the first is
    // what tells: it wakes here as the game would wake it.
    let mut session = common::open_edited_sample(SAMPLE, |gamestate, _| {
        crate::common::damage::rewrite(
            gamestate,
            "country",
            ORDINARY,
            "type=\"fallen_empire\"",
            "type=\"awakened_fallen_empire\"",
        );
    });
    assert_eq!(countries(heaven(&session).firsts()), [ORDINARY]);
    refusal(&mut session, start(OTHER, ORDINARY));
    refusal(&mut session, start(MACHINE, OTHER));
    session.apply(start(ORDINARY, OTHER)).expect("set up");
    let written = current(&session);
    let written = String::from_utf8_lossy(&written);
    assert!(!written.contains(HEAVEN.wakes_ordinary));
    assert!(written.contains(HEAVEN.declares));
}

#[test]
fn a_save_that_could_not_have_one_is_refused() {
    let mut awake = Session::open(SAMPLE_4_5_LATE).expect("open 4.5-late");
    let found = heaven(&awake);
    let hive = found.awake().expect("one is awake");
    assert_eq!((hive.country, hive.kind), (12, FallenKind::Hive));
    assert_eq!(found.rivals(12).count(), 0);
    refusal(&mut awake, start(12, 14));

    let mut late = Session::open(SAMPLE_4_6_LATE).expect("open 4.6-late");
    assert!(heaven(&late).dlc);
    refusal(&mut late, start(0, 234_881_035));
    refusal(&mut late, start(234_881_035, 234_881_035));
    refusal(&mut late, start(234_881_035, 999_999));
    for flag in [HEAVEN.rival_woken, HEAVEN.begun] {
        let name = flag.to_owned();
        late.apply(Op::AddFlag {
            holder: FlagHolder::Galaxy,
            name,
        })
        .expect("flag");
        refusal(&mut late, start(16_777_226, 234_881_035));
    }
    assert_eq!(heaven(&late).stage, HeavenStage::Begun);

    let mut without = common::open_edited_sample(SAMPLE, |_, meta| {
        *meta = meta.replace(HEAVEN.dlc, "Another Story Pack");
    });
    assert!(!heaven(&without).dlc);
    refusal(&mut without, start(ORDINARY, OTHER));
}
