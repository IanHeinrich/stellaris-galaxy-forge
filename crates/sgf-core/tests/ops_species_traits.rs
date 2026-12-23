//! Adding and removing a species' traits on the sample saves: the diff each change writes is
//! snapshotted, and undo writes the original bytes back.

use sgf_core::entity::{EntityAddr, EntityKind, get_entity_source, get_species};
use sgf_core::ops::{Op, OpError};
use sgf_core::projections::galaxy::LocalisedNames;
use sgf_core::session::Session;

use crate::common;
use common::diff::snapshot_step;
use common::{
    Refused, current, holds, jariden, made_for, open, open_3_4, open_4_5, open_4_6, reopened,
};

/// The player's species in the 4.4 sample.
const HUMANS: u32 = 2_868_903_937;
const HUMANS_3_4: u32 = 1;
const KORINTH_4_5: u32 = 1_627_389_953;
const BEBAKI_4_6: u32 = 1_090_519_041;
/// The nameless row every save opens its table with, whose `traits` is empty.
const NOBODY: u32 = 0;
/// The species [`with_paragon`] makes.
const PARAGONS: u32 = 58;

const ORGANIC: &str = "trait_organic";
const ADAPTIVE: &str = "trait_adaptive";
const NOMADIC: &str = "trait_nomadic";
const WASTEFUL: &str = "trait_wasteful";
const CONTINENTAL: &str = "trait_pc_continental_preference";
const TUNDRA: &str = "trait_pc_tundra_preference";
const INTELLIGENT: &str = "trait_intelligent";

fn add(species: u32, key: &str) -> Op {
    Op::AddSpeciesTrait {
        species,
        r#trait: key.to_owned(),
    }
}

fn remove(species: u32, key: &str) -> Op {
    Op::RemoveSpeciesTrait {
        species,
        r#trait: key.to_owned(),
    }
}

fn traits(session: &Session, species: u32) -> Vec<String> {
    get_species(session.doc(), species)
        .expect("the species")
        .traits
}

/// Apply `op`, check that `species` then has the traits `after`, that the inverse is `inverse`, or
/// the whole row for `None`, and that undo and the inverse both write the original bytes.
#[track_caller]
fn change(
    mut session: Session,
    op: Op,
    species: u32,
    after: &[&str],
    inverse: Option<Op>,
    snapshot: Option<&str>,
) {
    let before = current(&session);
    let had = traits(&session, species);
    let result = match snapshot {
        Some(name) => snapshot_step(&mut session, name, op.clone()),
        None => session.apply(op.clone()).expect("apply"),
    };
    assert_eq!(traits(&session, species), after, "{op:?}");
    let written = current(&session);
    session.undo().expect("undo").expect("something to undo");
    assert!(holds(&session, &before), "{op:?}: undo");
    assert_eq!(traits(&session, species), had, "{op:?}: undone");
    session.redo().expect("redo").expect("something to redo");
    assert!(holds(&session, &written), "{op:?}: redo");
    match inverse {
        Some(inverse) => assert_eq!(result.inverse, inverse, "{op:?}"),
        None => assert!(matches!(result.inverse, Op::RestoreEntities { .. })),
    }
    session.apply_inverse(result.inverse).expect("the inverse");
    assert!(holds(&session, &before), "{op:?}: inverse");
}

/// The 4.4 sample with the `traits` block of the player's species, from the `=` on, as `block`.
fn with_block(block: &str) -> Session {
    common::open_edited(|gamestate| {
        let row = gamestate.find(&format!("\n\t{HUMANS}=\n")).expect("a row");
        let key = row + gamestate[row..].find("\t\ttraits=\n").expect("traits") + 9;
        let end = key + gamestate[key..].find("\n\t\t}\n").expect("its end") + 4;
        gamestate.replace_range(key..end, block);
    })
}

/// The 4.6 sample with a paragon added, whose species has the traits `traits`. The row of one
/// with none has no `traits` block.
fn with_paragon(traits: &[&str]) -> Session {
    let mut paragon = jariden();
    made_for(&mut paragon).traits = traits.iter().map(|&key| key.to_owned()).collect();
    let mut session = open_4_6();
    session
        .apply(Op::AddParagon {
            country: 0,
            paragon: Box::new(paragon),
        })
        .expect("add the paragon");
    session
}

#[test]
fn a_trait_goes_last_in_every_version() {
    change(
        open(),
        add(HUMANS, INTELLIGENT),
        HUMANS,
        &[
            ORGANIC,
            ADAPTIVE,
            NOMADIC,
            WASTEFUL,
            CONTINENTAL,
            INTELLIGENT,
        ],
        Some(remove(HUMANS, INTELLIGENT)),
        Some("added_4_4"),
    );
    change(
        open_3_4(),
        add(HUMANS_3_4, INTELLIGENT),
        HUMANS_3_4,
        &[ADAPTIVE, NOMADIC, WASTEFUL, CONTINENTAL, INTELLIGENT],
        Some(remove(HUMANS_3_4, INTELLIGENT)),
        Some("added_3_4"),
    );
    change(
        open_4_5(),
        add(KORINTH_4_5, INTELLIGENT),
        KORINTH_4_5,
        &[ORGANIC, "trait_communal", NOMADIC, CONTINENTAL, INTELLIGENT],
        Some(remove(KORINTH_4_5, INTELLIGENT)),
        None,
    );
    change(
        open_4_6(),
        add(BEBAKI_4_6, INTELLIGENT),
        BEBAKI_4_6,
        &[ORGANIC, "trait_pc_volcanic_preference", INTELLIGENT],
        Some(remove(BEBAKI_4_6, INTELLIGENT)),
        Some("added_4_6"),
    );
}

#[test]
fn a_trait_goes_into_an_empty_block_and_one_on_a_single_line() {
    for (session, snapshot) in [(open(), "added_first_4_4"), (open_3_4(), "added_first_3_4")] {
        change(
            session,
            add(NOBODY, ORGANIC),
            NOBODY,
            &[ORGANIC],
            Some(remove(NOBODY, ORGANIC)),
            Some(snapshot),
        );
    }
    change(
        with_block("{ }"),
        add(HUMANS, ORGANIC),
        HUMANS,
        &[ORGANIC],
        None,
        Some("added_to_empty_line"),
    );
    change(
        with_block("{ trait=\"trait_organic\" }"),
        add(HUMANS, NOMADIC),
        HUMANS,
        &[ORGANIC, NOMADIC],
        Some(remove(HUMANS, NOMADIC)),
        Some("added_on_one_line"),
    );
    change(
        with_block("{ trait=\"trait_organic\" trait=\"trait_nomadic\" }"),
        remove(HUMANS, ORGANIC),
        HUMANS,
        &[NOMADIC],
        None,
        None,
    );
}

#[test]
fn a_trait_taken_out_comes_back_in_its_place() {
    change(
        open(),
        remove(HUMANS, NOMADIC),
        HUMANS,
        &[ORGANIC, ADAPTIVE, WASTEFUL, CONTINENTAL],
        None,
        Some("removed_4_4"),
    );
    change(
        open_3_4(),
        remove(HUMANS_3_4, ADAPTIVE),
        HUMANS_3_4,
        &[NOMADIC, WASTEFUL, CONTINENTAL],
        None,
        Some("removed_3_4"),
    );
    change(
        open_4_6(),
        remove(BEBAKI_4_6, "trait_pc_volcanic_preference"),
        BEBAKI_4_6,
        &[ORGANIC],
        Some(add(BEBAKI_4_6, "trait_pc_volcanic_preference")),
        None,
    );
}

#[test]
fn a_trait_listed_twice_goes_with_both_lines() {
    let block = "\n\t\t{\n\t\t\ttrait=\"trait_nomadic\"\n\t\t\ttrait=\"trait_organic\"\n\t\t\t\
                 trait=\"trait_nomadic\"\n\t\t}";
    let session = with_block(block);
    assert_eq!(traits(&session, HUMANS), [NOMADIC, ORGANIC, NOMADIC]);
    change(
        session,
        remove(HUMANS, NOMADIC),
        HUMANS,
        &[ORGANIC],
        None,
        Some("removed_twice_listed"),
    );
    let refused = with_block(block).apply(add(HUMANS, NOMADIC)).unwrap_err();
    assert!(matches!(refused, OpError::Unchanged(_)), "{refused:?}");
}

#[test]
fn a_species_with_no_block_gets_one() {
    let session = with_paragon(&[]);
    assert!(traits(&session, PARAGONS).is_empty());
    let refused = session.clone().apply(remove(PARAGONS, ORGANIC));
    assert!(matches!(refused, Err(OpError::Unchanged(_))), "{refused:?}");
    // The block stands where a paragon who has the trait from the start has it.
    let mut given = session.clone();
    given.apply(add(PARAGONS, ORGANIC)).expect("the trait");
    assert!(holds(&given, &current(&with_paragon(&[ORGANIC]))));
    change(
        session,
        add(PARAGONS, ORGANIC),
        PARAGONS,
        &[ORGANIC],
        None,
        None,
    );
    let without = common::open_edited(|gamestate| {
        let row = gamestate.find(&format!("\n\t{HUMANS}=\n")).expect("a row");
        let start = row + gamestate[row..].find("\t\ttraits=\n").expect("traits");
        let end = start + gamestate[start..].find("\n\t\t}\n").expect("its end") + 5;
        gamestate.replace_range(start..end, "");
    });
    change(
        without,
        add(HUMANS, ORGANIC),
        HUMANS,
        &[ORGANIC],
        None,
        Some("added_block"),
    );
}

/// The row an op wrote takes the edits a row of the file does.
#[test]
fn a_species_an_op_added_gains_and_loses_traits() {
    let original = current(&open_4_6());
    let own: [&[&str]; 2] = [&["trait_enduring", "trait_pc_arctic_preference"], &[]];
    for own in own {
        let mut session = with_paragon(own);
        let gained = [own, &[NOMADIC]].concat();
        session.apply(add(PARAGONS, NOMADIC)).expect("the first");
        assert_eq!(traits(&session, PARAGONS), gained);
        session.apply(add(PARAGONS, ORGANIC)).expect("the second");
        session.apply(remove(PARAGONS, NOMADIC)).expect("remove");
        let left = [own, &[ORGANIC]].concat();
        assert_eq!(traits(&session, PARAGONS), left);
        assert_eq!(traits(&reopened(&mut session), PARAGONS), left);
        let edited = current(&session);

        for _ in 0..4 {
            session.undo().expect("undo").expect("something to undo");
        }
        assert!(holds(&session, &original), "{own:?}: undo");
        for _ in 0..4 {
            session.redo().expect("redo").expect("something to redo");
        }
        assert!(holds(&session, &edited), "{own:?}: redo");
    }
}

/// The game keeps opposites, two climates, no climate and a trait of another archetype.
#[test]
fn traits_the_game_would_not_offer_are_written_and_kept_in_the_file() {
    let mut session = open();
    let before = current(&session);
    let ops = [
        add(HUMANS, "trait_rapid_breeders"),
        add(HUMANS, "trait_slow_breeders"),
        add(HUMANS, "trait_robot_superconductive"),
        add(HUMANS, TUNDRA),
        remove(HUMANS, CONTINENTAL),
        remove(HUMANS, TUNDRA),
        remove(HUMANS, ORGANIC),
    ];
    let steps = ops.len();
    for op in ops {
        session.apply(op).expect("apply");
    }
    let left = [
        ADAPTIVE,
        NOMADIC,
        WASTEFUL,
        "trait_rapid_breeders",
        "trait_slow_breeders",
        "trait_robot_superconductive",
    ];
    assert_eq!(traits(&session, HUMANS), left);

    let again = reopened(&mut session);
    assert_eq!(traits(&again, HUMANS), left);
    assert!(holds(&again, &current(&session)));

    for _ in 0..steps {
        session.undo().expect("undo").expect("something to undo");
    }
    assert!(holds(&session, &before));
}

#[test]
fn an_edit_names_the_species_and_reports_its_row() {
    let mut session = open_4_6();
    let described =
        |session: &Session, op: Op| session.describe_op(&op).expect("a description").to_string();
    assert_eq!(
        described(&session, add(BEBAKI_4_6, INTELLIGENT)),
        "Gave Bebaki #1090519041 Intelligent"
    );
    assert_eq!(
        described(&session, add(NOBODY, INTELLIGENT)),
        "Gave species #0 Intelligent"
    );
    session.set_names(LocalisedNames::new(|key| {
        let text = match key {
            "SPEC_Bebaki" => "Bebaki of Beb",
            ORGANIC => "Biological",
            _ => return None,
        };
        Some(text.to_owned())
    }));
    assert_eq!(
        described(&session, remove(BEBAKI_4_6, ORGANIC)),
        "Removed Biological from Bebaki of Beb #1090519041"
    );
    let step = session.apply(remove(BEBAKI_4_6, ORGANIC)).expect("apply");
    let edit = session.edit_result(step);
    let touched = [EntityAddr::new(EntityKind::Species, BEBAKI_4_6)];
    assert_eq!(edit.touched_entities, touched);
    let source = get_entity_source(session.doc(), touched[0]).expect("the row");
    assert!(!source.text.contains(ORGANIC) && !source.changed.is_empty());
}

#[test]
fn a_trait_that_cannot_be_written_or_taken_out_is_refused() {
    let unknown: fn(&OpError) -> bool = |e| matches!(e, OpError::UnknownEntity { .. });
    let unchanged: fn(&OpError) -> bool = |e| matches!(e, OpError::Unchanged(_));
    let text: fn(&OpError) -> bool = |e| matches!(e, OpError::InvalidText { .. });
    let cases: [Refused<Op>; 8] = [
        (add(999_999, INTELLIGENT), unknown),
        (remove(999_999, ORGANIC), unknown),
        (add(HUMANS, ORGANIC), unchanged),
        (remove(HUMANS, INTELLIGENT), unchanged),
        (remove(NOBODY, ORGANIC), unchanged),
        (add(HUMANS, ""), |e| matches!(e, OpError::EmptyText { .. })),
        (add(HUMANS, "a trait"), text),
        (remove(HUMANS, "a={"), text),
    ];
    let mut session = open();
    for (op, expected) in cases {
        let error = session.apply(op.clone()).unwrap_err();
        assert!(expected(&error), "{op:?}: {error:?}");
    }
    assert!(!session.doc().is_dirty());
    for (op, message) in [
        (
            add(HUMANS, ORGANIC),
            "species 2868903937 already has trait trait_organic",
        ),
        (
            remove(HUMANS, INTELLIGENT),
            "species 2868903937 does not have trait trait_intelligent",
        ),
    ] {
        assert_eq!(session.apply(op).unwrap_err().to_string(), message);
    }
}
