//! A leader's traits and the trait picks a level brings, on the sample saves: the diff each
//! change writes is snapshotted, and the inverse writes the original bytes back.

use sgf_core::ops::{Op, OpError};
use sgf_core::projections::galaxy::LocalisedNames;
use sgf_core::session::Session;

use crate::common;
use crate::ops_leader::{
    DEAD, RULER_3_4, RULER_4_5, RULER_4_6, SCIENTIST, change, leader_text_of, level,
    level_offering, read, rewritten, rewritten_with,
};
use common::diff::snapshot_step;
use common::{Refused, current, holds, open, open_3_4, open_4_5, open_4_6};

/// The 4.6 player's scientist, whose one trait is Resilient.
const SCIENTIST_4_6: u32 = 67_108_890;
/// The player's first envoy in the 4.6 sample.
const ENVOY_4_6: u32 = 67_108_892;
fn add_trait(leader: u32, key: &str, replaces: &[&str]) -> Op {
    Op::AddLeaderTrait {
        leader,
        r#trait: key.to_owned(),
        replaces: replaces.iter().map(|&key| key.to_owned()).collect(),
    }
}

fn remove_trait(leader: u32, key: &str) -> Op {
    Op::RemoveLeaderTrait {
        leader,
        r#trait: key.to_owned(),
    }
}

const RESILIENT: &str = "leader_trait_resilient";
const RESILIENT_2: &str = "leader_trait_resilient_2";
const RESILIENT_3: &str = "leader_trait_resilient_3";
const GENIUS: &str = "leader_trait_spark_of_genius";
/// The 4.4 scientist's two, in file order.
const ADAPTABLE: &str = "leader_trait_adaptable";
const ROAMER: &str = "leader_trait_roamer";

/// Apply `op`, check that `leader` then has the traits `after`, and that the inverse is
/// `inverse`, or the whole leader for `None`, and writes the original bytes. The edit is
/// snapshotted as `snapshot`, and its description returned.
#[track_caller]
fn retrait(
    mut session: Session,
    op: Op,
    leader: u32,
    after: &[&str],
    inverse: Option<Op>,
    snapshot: Option<&str>,
) -> String {
    let before = current(&session);
    let result = match snapshot {
        Some(name) => snapshot_step(&mut session, name, op.clone()),
        None => session.apply(op.clone()).expect("apply"),
    };
    assert_eq!(read(&session, leader).traits, after, "{op:?}");
    match inverse {
        Some(inverse) => assert_eq!(result.inverse, inverse, "{op:?}"),
        None => assert!(matches!(result.inverse, Op::RestoreEntities { .. })),
    }
    session.apply_inverse(result.inverse).expect("the inverse");
    assert!(holds(&session, &before), "{op:?}");
    result.entry.description.to_string()
}

#[test]
fn a_trait_goes_last_or_where_the_game_writes_the_first() {
    retrait(
        open(),
        add_trait(SCIENTIST, GENIUS, &[]),
        SCIENTIST,
        &[ADAPTABLE, ROAMER, GENIUS],
        Some(remove_trait(SCIENTIST, GENIUS)),
        Some("trait_added_last_4_4"),
    );
    // This ruler has none, and an offer of two.
    retrait(
        open_4_6(),
        add_trait(RULER_4_6, GENIUS, &[]),
        RULER_4_6,
        &[GENIUS],
        Some(remove_trait(RULER_4_6, GENIUS)),
        Some("trait_added_first_4_6"),
    );
    for (session, leader) in [(open_4_5(), RULER_4_5), (open_4_6(), ENVOY_4_6)] {
        retrait(
            session,
            add_trait(leader, GENIUS, &[]),
            leader,
            &[GENIUS],
            Some(remove_trait(leader, GENIUS)),
            None,
        );
    }
}

#[test]
fn a_higher_tier_takes_the_place_of_the_lower_ones_the_leader_has() {
    retrait(
        open_4_6(),
        add_trait(SCIENTIST_4_6, RESILIENT_2, &[RESILIENT]),
        SCIENTIST_4_6,
        &[RESILIENT_2],
        Some(add_trait(SCIENTIST_4_6, RESILIENT, &[RESILIENT_2])),
        Some("trait_replaced_4_6"),
    );
    // The first of two keeps its place, and a tier the leader lacks is passed over.
    retrait(
        open(),
        add_trait(SCIENTIST, GENIUS, &[RESILIENT, ADAPTABLE]),
        SCIENTIST,
        &[GENIUS, ROAMER],
        Some(add_trait(SCIENTIST, ADAPTABLE, &[GENIUS])),
        None,
    );
    let tiers = || {
        rewritten_with(|leader| {
            leader
                .replacen(ADAPTABLE, RESILIENT_2, 1)
                .replacen(ROAMER, RESILIENT, 1)
        })
    };
    let description = retrait(
        tiers(),
        add_trait(SCIENTIST, RESILIENT_3, &[RESILIENT_2, RESILIENT]),
        SCIENTIST,
        &[RESILIENT_3],
        None,
        None,
    );
    assert!(
        description.ends_with(" Resilient 3 in place of Resilient 2 and Resilient"),
        "{description}"
    );
}

#[test]
fn a_trait_taken_out_comes_back_in_its_place() {
    retrait(
        open(),
        remove_trait(SCIENTIST, ROAMER),
        SCIENTIST,
        &[ADAPTABLE],
        Some(add_trait(SCIENTIST, ROAMER, &[])),
        Some("trait_removed_last_4_4"),
    );
    retrait(
        open(),
        remove_trait(SCIENTIST, ADAPTABLE),
        SCIENTIST,
        &[ROAMER],
        None,
        Some("trait_removed_first_4_4"),
    );
    retrait(
        open_4_6(),
        remove_trait(SCIENTIST_4_6, RESILIENT),
        SCIENTIST_4_6,
        &[],
        Some(add_trait(SCIENTIST_4_6, RESILIENT, &[])),
        None,
    );
    // Two lines of one trait, and one another tool left unquoted.
    for (from, to, removed, after) in [
        (ROAMER, ADAPTABLE, ADAPTABLE, &[][..]),
        (
            "\"leader_trait_roamer\"",
            "leader_trait_roamer",
            ROAMER,
            &[ADAPTABLE][..],
        ),
    ] {
        let op = remove_trait(SCIENTIST, removed);
        retrait(rewritten(from, to), op, SCIENTIST, after, None, None);
    }
}

#[test]
fn a_trait_is_named_as_the_install_names_it() {
    let mut session = open_4_6();
    let described =
        |session: &Session, op: Op| session.describe_op(&op).expect("a description").to_string();
    let genius = add_trait(SCIENTIST_4_6, GENIUS, &[]);
    assert_eq!(
        described(&session, genius.clone()),
        "Gave leader #67108890 Spark of genius"
    );
    session.set_names(LocalisedNames::new(|key| {
        let text = match key {
            GENIUS => "Spark of Genius",
            RESILIENT => "Resilient",
            RESILIENT_2 => "",
            _ => "Wen",
        };
        Some(text.to_owned())
    }));
    assert_eq!(
        described(&session, genius),
        "Gave Wen #67108890 Spark of Genius"
    );
    assert_eq!(
        described(
            &session,
            add_trait(SCIENTIST_4_6, RESILIENT_2, &[RESILIENT])
        ),
        "Gave Wen #67108890 Resilient 2 in place of Resilient"
    );
    assert_eq!(
        described(&session, remove_trait(SCIENTIST_4_6, RESILIENT)),
        "Removed Resilient from Wen #67108890"
    );
}

#[test]
fn a_trait_that_cannot_be_written_or_taken_out_is_refused() {
    let unknown: fn(&OpError) -> bool = |e| matches!(e, OpError::UnknownEntity { .. });
    let unchanged: fn(&OpError) -> bool = |e| matches!(e, OpError::Unchanged(_));
    let text: fn(&OpError) -> bool = |e| matches!(e, OpError::InvalidText { .. });
    let cases: [Refused<Op>; 10] = [
        (add_trait(999_999, GENIUS, &[]), unknown),
        (add_trait(DEAD, GENIUS, &[]), unknown),
        (remove_trait(DEAD, GENIUS), unknown),
        (add_trait(SCIENTIST, ROAMER, &[]), unchanged),
        // Its lower tier stays when the trait itself is there.
        (add_trait(SCIENTIST, ROAMER, &[ADAPTABLE]), unchanged),
        (remove_trait(SCIENTIST, GENIUS), unchanged),
        (add_trait(SCIENTIST, "", &[]), |e| {
            matches!(e, OpError::EmptyText { .. })
        }),
        (add_trait(SCIENTIST, "a trait", &[]), text),
        (add_trait(SCIENTIST, GENIUS, &["a\"trait"]), text),
        (remove_trait(SCIENTIST, "a={"), text),
    ];
    let mut session = open();
    for (op, expected) in cases {
        let error = session.apply(op.clone()).unwrap_err();
        assert!(expected(&error), "{op:?}: {error:?}");
    }
    assert!(!session.doc().is_dirty());
    assert_eq!(
        session
            .apply(add_trait(SCIENTIST, ROAMER, &[]))
            .unwrap_err()
            .to_string(),
        "leader 687865873 already has trait leader_trait_roamer"
    );

    let mut session = open_3_4();
    for op in [
        add_trait(RULER_3_4, GENIUS, &[]),
        remove_trait(RULER_3_4, GENIUS),
    ] {
        let error = session.apply(op).unwrap_err();
        assert!(matches!(error, OpError::VersionTooOld(_)), "{error:?}");
    }
    assert!(!session.doc().is_dirty());
}

/// The leader's level and waiting picks, and its `available_trait` lines without their key.
fn picks(session: &Session, leader: u32) -> (u32, u32, Vec<String>) {
    let offered = leader_text_of(session, leader)
        .lines()
        .filter_map(|line| line.trim().strip_prefix("available_trait=\""))
        .map(|key| key.trim_end_matches('"').to_owned())
        .collect();
    let view = read(session, leader);
    (view.level, view.trait_picks, offered)
}

#[test]
fn a_raise_adds_a_trait_pick_a_level_behind_the_offer() {
    let offer = [GENIUS, "leader_trait_eager"];
    let raise = |level| level_offering(SCIENTIST_4_6, level, &offer);
    let raised = change(
        open_4_6(),
        raise(5),
        SCIENTIST_4_6,
        true,
        "raised_with_picks_4_6",
    );
    assert_eq!((raised.level, raised.trait_picks), (5, 4));

    // One pick has none behind it, and more of them go behind the offer already there.
    let mut session = open_4_6();
    let mut lines = vec![(1, 0, Vec::new())];
    assert_eq!(picks(&session, SCIENTIST_4_6), lines[0]);
    let mut undo = Vec::new();
    for (level, waiting) in [(2, 1), (4, 3), (10, 9), (12, 9)] {
        let result = session.apply(raise(level)).expect("raise");
        undo.push(result.inverse);
        lines.push((level, waiting, offer.map(str::to_owned).to_vec()));
        assert_eq!(picks(&session, SCIENTIST_4_6), lines[lines.len() - 1]);
        let one = !leader_text_of(&session, SCIENTIST_4_6).contains("available_trait_selections");
        assert_eq!(one, waiting == 1, "level {level}");
    }
    // Lowering takes the picks back, the offer last.
    for inverse in undo.into_iter().rev() {
        assert!(matches!(inverse, Op::SetLeaderLevel { .. }), "{inverse:?}");
        lines.pop();
        session.apply(inverse).expect("lower");
        assert_eq!(picks(&session, SCIENTIST_4_6), lines[lines.len() - 1]);
    }
    assert!(holds(&session, session.doc().original()));
}

#[test]
fn a_lowered_leader_gives_the_picks_back_and_its_inverse_the_offer() {
    // The 4.6 ruler is level 1 with an offer of its own.
    let mut session = open_4_6();
    let (_, _, own) = picks(&session, RULER_4_6);
    assert_eq!(own.len(), 2);
    session.apply(level(RULER_4_6, 3)).expect("raise");
    assert_eq!(picks(&session, RULER_4_6), (3, 3, own.clone()));
    let before = current(&session);
    let lowered = session.apply(level(RULER_4_6, 2)).expect("lower");
    assert_eq!(picks(&session, RULER_4_6), (2, 2, own.clone()));
    session.apply(lowered.inverse).expect("raise again");
    assert!(holds(&session, &before));

    let mut session = rewritten_with(|leader| {
        leader
            .replacen("\t\texperience=723\n", "", 1)
            .replacen(
                "\n\t\ttraits=",
                "\n\t\tavailable_trait=\"leader_trait_eager\"\n\t\ttraits=",
                1,
            )
            .replacen("level=2", "level=3", 1)
    });
    let before = current(&session);
    let lowered = session.apply(level(SCIENTIST, 1)).expect("lower by two");
    assert_eq!(picks(&session, SCIENTIST), (1, 0, Vec::new()));
    // The leader had one pick, not the two these levels would bring.
    assert!(matches!(lowered.inverse, Op::RestoreEntities { .. }));
    session.apply_inverse(lowered.inverse).expect("the inverse");
    assert!(holds(&session, &before));

    let lowered = session.apply(level(SCIENTIST, 2)).expect("lower by one");
    assert_eq!(
        lowered.inverse,
        level_offering(SCIENTIST, 3, &["leader_trait_eager"])
    );
    session.apply(lowered.inverse).expect("raise again");
    assert!(holds(&session, &before));
}

/// A mod may name a trait in a way no op takes, and an inverse still has to write it back.
#[test]
fn an_offer_of_an_odd_key_comes_back_with_the_whole_leader() {
    let mut session = rewritten_with(|leader| {
        leader.replacen("\t\texperience=723\n", "", 1).replacen(
            "\n\t\ttraits=",
            "\n\t\tavailable_trait=\"an odd trait\"\n\t\ttraits=",
            1,
        )
    });
    let before = current(&session);
    let lowered = session.apply(level(SCIENTIST, 1)).expect("lower");
    assert_eq!(picks(&session, SCIENTIST), (1, 0, Vec::new()));
    session.apply_inverse(lowered.inverse).expect("the inverse");
    assert!(holds(&session, &before));
}

/// Without an offer there is nothing on the table for the game to roll the rest behind.
#[test]
fn a_raise_brings_no_picks_without_an_offer_nor_to_an_envoy_nor_in_a_3_x_save() {
    let offer = [GENIUS];
    for (what, mut session, op, leader) in [
        (
            "no offer",
            open_4_6(),
            level(SCIENTIST_4_6, 5),
            SCIENTIST_4_6,
        ),
        (
            "an envoy",
            open_4_6(),
            level_offering(ENVOY_4_6, 5, &offer),
            ENVOY_4_6,
        ),
        (
            "3.4",
            open_3_4(),
            level_offering(RULER_3_4, 5, &offer),
            RULER_3_4,
        ),
    ] {
        session.apply(op).expect(what);
        assert_eq!(picks(&session, leader), (5, 0, Vec::new()), "{what}");
    }
    // One of the offers that wait without a table, which a raise puts one on.
    let mut session = rewritten(
        "\n\t\ttraits=",
        "\n\t\tavailable_trait_selections=1\n\t\ttraits=",
    );
    let op = level_offering(SCIENTIST, 4, &offer);
    session.apply(op).expect("raise by two");
    assert_eq!(picks(&session, SCIENTIST), (4, 3, vec![GENIUS.to_owned()]));

    let error = open_4_6()
        .apply(level_offering(SCIENTIST_4_6, 5, &["a trait"]))
        .unwrap_err();
    assert!(matches!(error, OpError::InvalidText { .. }), "{error:?}");
}
