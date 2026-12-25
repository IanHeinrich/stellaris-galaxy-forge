//! The planet class op on the 4.5 sample: the diff each change produces is snapshotted,
//! undo puts the original bytes back, and the refusals name what they refuse.
//! The install's rules for each class are written out here, as the app sends them.

use sgf_core::entity::{EntityKind, get_planet_page};
use sgf_core::ops::{ClassChange, Op, PlanetClassRule, PlanetLook};
use sgf_core::session::Session;

use crate::common;
use common::diff::round_trip_step;
use common::edit::planet_text;
use common::examples::{ADDED_BODY, meissa_v};
use common::{SAMPLE_4_5, current, open_4_5, open_edited_sample};

/// What the install says of `class`, as far as these tests need it.
fn rule(class: &str) -> PlanetClassRule {
    let (change, models) = match class {
        "pc_continental" => (ClassChange::Any, 4),
        "pc_ocean" | "pc_arid" => (ClassChange::Any, 3),
        "pc_nuked" => (ClassChange::Any, 1),
        "pc_barren" => (ClassChange::Uncolonised, 3),
        "pc_gas_giant" => (ClassChange::Uncolonised, 5),
        "pc_city" => (ClassChange::Uncolonised, 1),
        _ => (ClassChange::Never, 1),
    };
    PlanetClassRule {
        class: class.to_owned(),
        change,
        models,
    }
}

fn set(planet: u32, from: &str, to: &str) -> Op {
    Op::SetBodyClass {
        body: planet,
        from: rule(from),
        to: rule(to),
        look: None,
    }
}

/// Planet `id`'s class, model index and model, as its page reads them from the bytes.
fn look(session: &Session, id: u32) -> (String, Option<String>) {
    let page = get_planet_page(session.doc(), id).unwrap_or_else(|e| panic!("planet {id}: {e}"));
    (page.class, page.entity_name)
}

/// Snapshot `planet` made `to`, check the page reads it, that undo puts the original bytes back,
/// and that the details refresh in place. Returns the session as edited.
fn change(planet: u32, from: &str, to: &str, snapshot: &str) -> Session {
    let mut session = common::warm(open_4_5());
    let step = common::field_step(&mut session, snapshot, set(planet, from, to), |s| {
        look(s, planet)
    });
    assert_eq!(step.result.details_stale.len(), 1, "{snapshot}: stale");
    assert!(!step.result.reclassifies);
    assert!(session.built_details().is_some(), "{snapshot}: kept");
    assert_eq!(step.after, (to.to_owned(), None));
    session
}

/// [`change`], then `planet` made `from` again, which writes the original bytes.
fn change_and_back(planet: u32, from: &str, to: &str, snapshot: &str) {
    let mut session = change(planet, from, to, snapshot);
    session
        .apply(set(planet, to, from))
        .expect("change it back");
    assert_eq!(
        current(&session),
        session.doc().original(),
        "{snapshot}: back"
    );
}

/// Barren 585, uncolonised, becomes an ocean world: `entity=2` fits its three models.
#[test]
fn an_uncolonised_planet_changes_class() {
    change_and_back(585, "pc_barren", "pc_ocean", "class_uncolonised_4_5");
}

/// Planet 3318 has Previously Terraformed as its model: it goes, and bit 2 stays.
#[test]
fn a_model_of_its_own_goes_with_the_old_class() {
    change(3318, "pc_continental", "pc_arid", "class_model_4_5");
}

/// Gas giant 39 has `entity=3`, past barren's three models, so it goes back to 0.
#[test]
fn a_model_index_the_new_class_lacks_goes_back_to_0() {
    change(39, "pc_gas_giant", "pc_barren", "class_entity_reset_4_5");
}

/// Planet 2 is the player's capital, continental: an ocean world keeps its colony as it is.
#[test]
fn a_colony_changes_to_another_standard_class() {
    change_and_back(2, "pc_continental", "pc_ocean", "class_colony_4_5");
}

/// Deneb II (1415), a gas giant with `entity=3` and a model of its own, loses both, and a
/// change back to a gas giant brings neither with it.
#[test]
fn a_model_and_its_index_go_with_the_old_class() {
    let mut session = change(
        1415,
        "pc_gas_giant",
        "pc_barren",
        "class_model_and_index_4_5",
    );
    session
        .apply(set(1415, "pc_barren", "pc_gas_giant"))
        .expect("change it back");
    assert_eq!(look(&session, 1415), ("pc_gas_giant".to_owned(), None));
    assert!(planet_text(&session, 1415).contains("\n\t\t\tentity=0\n"));
}

/// Ruinous Core (4913) shows the junk heap: `picture` goes with the old class, as the
/// game's `change_pc` takes it.
#[test]
fn a_landscape_of_its_own_goes_with_the_old_class() {
    change(4913, "pc_nuked", "pc_arid", "class_landscape_4_5");
}

/// Meissa V, added this session as a barren world, becomes an ocean world, and undo and a change
/// back each put back the planet as it was added.
#[test]
fn a_planet_added_this_session_changes_class() {
    let mut session = open_4_5();
    session.apply(meissa_v()).expect("add Meissa V");
    let added = current(&session);
    round_trip_step(
        &mut session,
        "class of an added planet",
        set(ADDED_BODY, "pc_barren", "pc_ocean"),
    );
    assert_eq!(look(&session, ADDED_BODY), ("pc_ocean".to_owned(), None));
    session
        .apply(set(ADDED_BODY, "pc_ocean", "pc_barren"))
        .expect("change it back");
    assert_eq!(current(&session), added);
}

#[test]
fn a_class_change_is_refused_for_stars_fixed_classes_and_colonies() {
    let mut session = open_4_5();
    let refusals = [
        (
            set(99_999, "pc_barren", "pc_ocean"),
            "planet 99999 does not exist",
        ),
        (
            set(584, "pc_g_star", "pc_barren"),
            "Xu Nur #584 is a star; its star type is changed on the star's page",
        ),
        (
            set(585, "pc_barren", "pc_g_star"),
            "pc_g_star is a class no planet is changed to or from",
        ),
        (
            set(585, "pc_barren", "pc_habitat"),
            "pc_habitat is a class no planet is changed to or from",
        ),
        (
            set(6268, "pc_habitat", "pc_barren"),
            "pc_habitat is a class no planet is changed to or from",
        ),
        (
            set(2, "pc_continental", "pc_barren"),
            "planet 2 is a colony, and a colony cannot be changed to or from pc_barren",
        ),
        (
            set(2, "pc_continental", "pc_city"),
            "planet 2 is a colony, and a colony cannot be changed to or from pc_city",
        ),
        (
            set(585, "pc_desert", "pc_ocean"),
            "planet 585 is pc_barren, not pc_desert",
        ),
        (
            set(585, "pc_barren", "pc_barren"),
            "Xu Nur I #585 is already pc_barren",
        ),
        (set(585, "pc_barren", ""), "empty text for: a planet class"),
    ];
    common::assert_refusals(&mut session, refusals);
}

/// A colony may still go to a class open to colonies whose one model it lacks the index of.
#[test]
fn a_colony_made_nuked_takes_its_one_model() {
    let mut session = open_4_5();
    session
        .apply(set(2, "pc_continental", "pc_nuked"))
        .expect("a colony made a tomb world");
    let entity = common::entity_text(&session, EntityKind::Planet, 2);
    assert!(entity.contains("\n\t\t\tplanet_class=\"pc_nuked\"\n"));
    assert!(entity.contains("\n\t\t\tentity=0\n"), "{entity}");
}

fn with_look(look: PlanetLook) -> Op {
    Op::SetBodyClass {
        body: 585,
        from: rule("pc_barren"),
        to: rule("pc_ocean"),
        look: Some(look),
    }
}

#[test]
fn a_look_is_written_only_when_it_is_a_model_the_class_has() {
    let mut session = open_4_5();
    let refusals = [
        (
            PlanetLook {
                entity: None,
                entity_name: Some("two words".to_owned()),
                picture: None,
            },
            "\"two words\" cannot be written as a planet model",
        ),
        (
            PlanetLook {
                entity: None,
                entity_name: Some(String::new()),
                picture: None,
            },
            "empty text for: a planet model",
        ),
        (
            PlanetLook {
                entity: Some(3),
                entity_name: None,
                picture: None,
            },
            "pc_ocean has 3 models, so planet 585 cannot take model 3",
        ),
        (
            PlanetLook {
                entity: None,
                entity_name: None,
                picture: Some("two words".to_owned()),
            },
            "\"two words\" cannot be written as a landscape",
        ),
    ];
    for (look, message) in refusals {
        let error = session.apply(with_look(look)).expect_err(message);
        assert_eq!(error.to_string(), message);
    }
    assert!(!session.doc().is_dirty());

    session
        .apply(with_look(PlanetLook {
            entity: Some(1),
            entity_name: Some("ocean_paradise_planet_01_entity".to_owned()),
            picture: None,
        }))
        .expect("a model the class has");
    assert_eq!(
        look(&session, 585),
        (
            "pc_ocean".to_owned(),
            Some("ocean_paradise_planet_01_entity".to_owned())
        )
    );
}

/// Planet 936 has a megastructure, which the class change leaves out of what it can move.
#[test]
fn a_planet_with_a_megastructure_keeps_its_class() {
    let mut session = open_4_5();
    let class = look(&session, 936).0;
    let held = PlanetClassRule {
        class,
        change: ClassChange::Uncolonised,
        models: 3,
    };
    let error = session
        .apply(Op::SetBodyClass {
            body: 936,
            from: held,
            to: rule("pc_barren"),
            look: None,
        })
        .expect_err("a megastructure");
    assert_eq!(
        error.to_string(),
        "planet 936 has a megastructure, so it keeps its class"
    );
    assert!(!session.doc().is_dirty());
}

/// `colony=4294967295` is the null id: the planet has no colony, as its page reads it.
#[test]
fn a_null_colony_is_no_colony() {
    let mut session = open_edited_sample(SAMPLE_4_5, |gamestate, _| {
        let start = gamestate.find("\n\t\t585=\n").expect("planet 585");
        let class = start
            + gamestate[start..]
                .find("\n\t\t\tplanet_class=")
                .expect("its class");
        gamestate.insert_str(class, "\n\t\t\tcolony=4294967295");
    });
    session
        .apply(set(585, "pc_barren", "pc_ocean"))
        .expect("a planet with a null colony changes as an uncolonised one does");
}
