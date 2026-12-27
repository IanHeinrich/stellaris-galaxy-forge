//! The planet model op on the 4.5 sample: the diff each change produces is snapshotted, the
//! planet page and the system details read the model back, and undo puts the original bytes
//! back.

use sgf_core::entity::EntityKind;
use sgf_core::entity::get_planet_page;
use sgf_core::format::save::details::HeuristicResolver;
use sgf_core::ops::Op;
use sgf_core::projections::galaxy::StarClasses;
use sgf_core::session::Session;

use crate::common;
use common::diff::snapshot_step;
use common::{current, open_4_5, open_4_6};

const PARADISE: &str = "ocean_paradise_planet_01_entity";

fn set(planet: u32, entity: Option<&str>) -> Op {
    Op::SetBodyModel {
        body: planet,
        entity: entity.map(str::to_owned),
    }
}

/// Planet `id`'s model, as its page reads it from the session's bytes.
fn model(session: &Session, id: u32) -> Option<String> {
    let page = get_planet_page(session.doc(), id).unwrap_or_else(|e| panic!("planet {id}: {e}"));
    page.entity_name
}

/// Planet `id`'s model as its system's details read it, from the projection built before the
/// edit, and which of its class's models it has.
fn drawn_model(session: &Session, id: u32) -> (Option<String>, Option<u32>) {
    let page = get_planet_page(session.doc(), id).unwrap_or_else(|e| panic!("planet {id}: {e}"));
    let system = page.system.expect("the planet's system");
    let details = session.built_details().expect("the details kept");
    let resolved = details.resolve(system, &HeuristicResolver, false);
    let planets = resolved.expect("the system's details").planets;
    let planet = planets
        .into_iter()
        .find(|p| p.id == id)
        .expect("the planet");
    (planet.entity_name, planet.entity)
}

/// Planet `id`'s `binary_flags`, as the session's bytes now hold it.
fn flags(session: &Session, id: u32) -> Option<String> {
    const KEY: &str = "\n\t\t\tbinary_flags=";
    let entity = common::entity_text(session, EntityKind::Planet, id);
    let at = entity.find(KEY)? + KEY.len();
    Some(entity[at..].lines().next().unwrap_or_default().to_owned())
}

/// Snapshot `entity` on `planet`, then check the page reads it, and that undo puts the
/// original bytes and model back and redo the new one.
fn change(planet: u32, entity: Option<&str>, snapshot: &str) -> Session {
    let mut session = open_4_5();
    let step = common::field_step(&mut session, snapshot, set(planet, entity), |s| {
        model(s, planet)
    });
    assert_eq!(step.after.as_deref(), entity, "{snapshot}");
    assert!(!step.result.reclassifies);
    session
}

/// Barren 585 has no model and no `binary_flags`: the line goes after `entity=2`, and no
/// flag is written.
#[test]
fn a_planet_is_given_a_model_after_its_entity_line() {
    let session = change(585, Some(PARADISE), "model_set_4_5");
    assert_eq!(flags(&session, 585), None);
}

/// The install facts of a session whose stars of class `pc_g_star` a planet's model hides.
fn hides_g_stars() -> StarClasses {
    StarClasses {
        ordinary: ["pc_g_star".to_owned()].into(),
        hiding: [PARADISE.to_owned()].into(),
        ..StarClasses::default()
    }
}

/// Star 584 is a G star. It takes a star's model where a planet does, and keeps its class.
#[test]
fn a_star_is_given_a_model_after_its_entity_line() {
    let session = change(584, Some("pulsar_entity"), "model_star_4_5");
    let page = get_planet_page(session.doc(), 584).expect("the star's page");
    assert_eq!(page.class, "pc_g_star");
}

/// Star 1392 is a brown dwarf, which the game draws as it does a planet.
#[test]
fn a_brown_dwarf_takes_a_planets_model() {
    let mut session = open_4_5();
    session.set_star_classes(hides_g_stars());
    let given = session.apply(set(1392, Some(PARADISE)));
    given.expect("give the brown dwarf a planet's model");
    assert_eq!(model(&session, 1392).as_deref(), Some(PARADISE));
}

/// With no install nothing says which models hide a star, so none is refused, and neither is
/// one on a star of a class the install lacks.
#[test]
fn a_star_not_known_to_vanish_takes_any_model() {
    let lacks_its_class = StarClasses {
        ordinary: ["pc_a_star".to_owned()].into(),
        ..hides_g_stars()
    };
    for facts in [StarClasses::default(), lacks_its_class] {
        let mut session = open_4_5();
        session.set_star_classes(facts);
        let given = session.apply(set(584, Some(PARADISE)));
        given.expect("give the star a planet's model");
        assert_eq!(model(&session, 584).as_deref(), Some(PARADISE));
    }
}

/// Planet 3318 holds Previously Terraformed from its initializer, with bit 2: the model is
/// rewritten in place and the bit stays.
#[test]
fn a_model_is_replaced_in_place() {
    let session = change(3318, Some(PARADISE), "model_replace_4_5");
    assert_eq!(flags(&session, 3318).as_deref(), Some("322"));
}

/// Deneb II (1415) holds an initializer gas giant model, `binary_flags=74`: taking the model
/// off clears bit 2 as well.
#[test]
fn a_model_is_taken_off_with_its_initializer_bit() {
    let session = change(1415, None, "model_clear_4_5");
    assert_eq!(flags(&session, 1415).as_deref(), Some("72"));
}

/// No sample planet holds a model with only bit 2 and 64 set, so planet 3318 (322: a ring,
/// the model's bit and 64) loses its ring first. Taking the model off then leaves only 64,
/// and the statement goes.
#[test]
fn a_model_is_taken_off_and_a_flags_statement_left_with_64_goes() {
    let mut session = open_4_5();
    session
        .apply(Op::SetBodyRing {
            body: 3318,
            ring: false,
        })
        .expect("take the ring off");
    assert_eq!(flags(&session, 3318).as_deref(), Some("66"));
    let ringless = current(&session);

    snapshot_step(&mut session, "model_clear_flags_go_4_5", set(3318, None));
    assert_eq!(flags(&session, 3318), None);
    assert_eq!(model(&session, 3318), None);
    session.undo().expect("undo").expect("something to undo");
    assert_eq!(current(&session), ringless);
    assert_eq!(flags(&session, 3318).as_deref(), Some("66"));
}

/// Habitat 6268's model came from `set_planet_entity`, so it has no bit 2 to clear.
#[test]
fn a_scripted_model_is_taken_off_and_the_flags_stay() {
    let mut session = open_4_5();
    let result = session.apply(set(6268, None)).expect("take the model off");
    assert_eq!(
        result.entry.description.to_string(),
        "Took the model mammalian_01_habitat_phase_03_entity off paradisiacal habitat science #6268"
    );
    assert_eq!(model(&session, 6268), None);
    assert_eq!(flags(&session, 6268).as_deref(), Some("65"));
}

/// The system view draws from the details: they read a model given and one taken off in
/// place, through undo too, and the op names the planet's system as stale. Which of its class's
/// models the planet has stays as it was.
#[test]
fn the_system_details_read_the_model_in_place() {
    let mut session = open_4_5();
    session.warm_details().expect("build details");
    assert_eq!(drawn_model(&session, 585), (None, Some(2)));
    let given = session
        .apply(set(585, Some(PARADISE)))
        .expect("give 585 a model");
    assert_eq!(given.details_stale, [1]);
    let paradise = Some(PARADISE.to_owned());
    assert_eq!(drawn_model(&session, 585), (paradise, Some(2)));
    session.undo().expect("undo").expect("something to undo");
    assert_eq!(drawn_model(&session, 585), (None, Some(2)));

    let (held, own) = drawn_model(&session, 1415);
    assert_eq!(held.as_deref(), Some("gas_giant_02_entity"));
    let taken = session
        .apply(set(1415, None))
        .expect("take 1415's model off");
    assert_eq!(taken.details_stale.len(), 1);
    assert_eq!(drawn_model(&session, 1415), (None, own));
}

/// 2,986 of the 4.6 day-one sample's 6,348 bodies hold an `entity` past 0, counted in the save's text.
#[test]
fn the_system_details_say_which_of_its_classs_models_each_body_has() {
    let session = open_4_6();
    let details = session.details().expect("the details");
    let models: Vec<Option<u32>> = session
        .graph()
        .order
        .iter()
        .filter_map(|&system| details.resolve(system, &HeuristicResolver, false))
        .flat_map(|system| system.planets)
        .map(|planet| planet.entity)
        .collect();
    assert_eq!(models.len(), 6348);
    assert_eq!(
        models.iter().filter(|m| m.is_some_and(|n| n > 0)).count(),
        2986
    );
}

#[test]
fn a_model_is_refused_where_it_hides_a_star_on_an_unknown_planet_or_for_no_change() {
    let mut session = open_4_5();
    session.set_star_classes(hides_g_stars());
    let refusals = [
        (set(99_999, Some(PARADISE)), "Planet #99999 doesn't exist."),
        (
            set(584, Some(PARADISE)),
            "Can't give Xu Nur #584 a planet model, because it's a star.",
        ),
        (
            set(585, None),
            "Can't take the model off Xu Nur I #585, because it has none of its own.",
        ),
        (
            set(3318, Some("previously_terraformed_planet_entity")),
            "The model of Eliathion I #3318 is already previously_terraformed_planet_entity.",
        ),
        (
            set(585, Some("")),
            "Nothing was entered for a planet model.",
        ),
    ];
    common::assert_refusals(&mut session, refusals);
    let error = session
        .apply(set(585, Some("two words")))
        .expect_err("not an identifier");
    assert!(error.to_string().contains("two words"), "{error}");
    assert!(!session.doc().is_dirty());
    assert!(session.history().undo.is_empty());
}
