//! What a planet's deletion says and refuses, and the deletions that follow other edits: undo
//! puts a dig site back, and an added or reclassed planet is deleted.

use sgf_core::entity::get_planet_page;
use sgf_core::ops::{ClassChange, Op, PlanetClassRule};
use sgf_core::session::Session;

use crate::common;
use crate::ops_remove_planet::{delete, remove_colony};
use common::diff::consistent_step;
use common::examples::{ADDED_BODY, meissa_v};
use common::{current, open_3_4, open_4_5, text};

#[test]
fn a_dig_site_goes_with_its_planet_and_comes_back_on_undo() {
    let mut session = open_4_5();
    let before = get_planet_page(session.doc(), 703)
        .expect("the planet")
        .dig_site;
    let result = session.apply(delete(703)).expect("delete");
    assert_eq!(
        result.entry.description.to_string(),
        "Deleted planet Spjuuht #703, and a dig site"
    );
    let lost = |text: &str| text.matches("type=\"site_lost_moments\"").count();
    assert_eq!(lost(&text(&session)) + 1, lost(&text(&open_4_5())));
    session.undo().expect("undo").expect("an edit");
    let after = get_planet_page(session.doc(), 703)
        .expect("the planet")
        .dig_site;
    assert!(before.is_some());
    assert_eq!(after, before);
    assert_eq!(current(&session), session.doc().original());
}

#[test]
fn the_descriptions_name_what_goes() {
    let mut session = open_4_5();
    let moons = session.apply(delete(99)).expect("delete");
    assert_eq!(
        moons.entry.description.to_string(),
        "Deleted planet #99 and its 2 moons"
    );
    let moon = session.apply(delete(23)).expect("delete");
    assert_eq!(moon.entry.description.to_string(), "Deleted moon #23");
    let colonised = session.apply(delete(528)).expect("delete");
    assert_eq!(
        colonised.entry.description.to_string(),
        "Deleted planet Boibos I #528 and its moon, with a colony"
    );
    let text = text(&session);
    for id in [99, 100, 101, 23, 528] {
        assert!(text.contains(&format!("\n\t\t{id}=none\n")), "{id}");
    }
}

/// The refusal `op` gets on `session`, as the app shows it.
fn refusal(mut session: Session, op: Op) -> String {
    let before = current(&session);
    let error = session.apply(op).expect_err("a refusal");
    assert_eq!(current(&session), before);
    error.to_string()
}

/// A refusal's name, the sample, the op and the message.
type Refused = (&'static str, fn() -> Session, Op, &'static str);

#[test]
fn what_is_refused() {
    let cases: [Refused; 5] = [
        (
            "star",
            open_4_5,
            delete(0),
            "Can't delete Alari system #0, because it's a star. Only a planet or moon can be deleted.",
        ),
        (
            "ring world",
            open_4_5,
            delete(2445),
            "Can't delete Ring Section #2445, because it is a ring world section, so delete the whole ring world instead.",
        ),
        (
            "no colony",
            open_4_5,
            remove_colony(71),
            "There's no colony on planet #71.",
        ),
        (
            "megastructure",
            open_4_5,
            delete(936),
            "Can't delete Sargas II #936, because it has a megastructure, so delete the megastructure first.",
        ),
        (
            "3.x",
            open_3_4,
            delete(1),
            "This edit needs a save from Stellaris 4.0 or later. This save is from Cepheus v3.4.5.",
        ),
    ];
    for (name, session, op, expected) in cases {
        assert_eq!(refusal(session(), op), expected, "{name}");
    }
}

/// A body added since the file was opened goes with its survey and anomaly: the file is as it
/// was before the add, and the same edits after that write what they wrote.
#[test]
fn an_added_body_is_deleted_as_if_never_added() {
    let surveyed = Op::SetSurveyed {
        country: 0,
        body: ADDED_BODY,
        surveyed: true,
    };
    let found = Op::AddAnomaly {
        body: ADDED_BODY,
        category: "asteroid_uninhabitable_category".to_owned(),
    };
    for edits in [vec![meissa_v()], vec![meissa_v(), surveyed, found]] {
        let mut session = open_4_5();
        let before = current(&session);
        for op in edits.clone() {
            session.apply(op).expect("an edit before the deletion");
        }
        let added = current(&session);
        let result = consistent_step(&mut session, "delete", delete(ADDED_BODY));
        assert_eq!(
            result.entry.description.to_string(),
            format!("Deleted planet Meissa V #{ADDED_BODY}")
        );
        assert_eq!(current(&session), before);
        for op in edits {
            session.apply(op).expect("the edit again");
        }
        assert_eq!(current(&session), added);
    }
}

/// Barren 585, with its moon, made an ocean world, and Meissa V, added this session, made one too:
/// each is deleted, and undo puts back the planet with its new class.
#[test]
fn a_planet_whose_class_changed_is_deleted() {
    let rule = |class: &str, change| PlanetClassRule {
        class: class.to_owned(),
        change,
        models: 3,
    };
    let ocean = |planet| Op::SetBodyClass {
        body: planet,
        from: rule("pc_barren", ClassChange::Uncolonised),
        to: rule("pc_ocean", ClassChange::Any),
        districts: Vec::new(),
        model: None,
    };
    let cases = [
        (vec![ocean(585)], 585, "Xu Nur I", " and its moon"),
        (
            vec![meissa_v(), ocean(ADDED_BODY)],
            ADDED_BODY,
            "Meissa V",
            "",
        ),
    ];
    for (edits, planet, name, moons) in cases {
        let mut session = open_4_5();
        for op in edits {
            session.apply(op).expect("an edit before the deletion");
        }
        let changed = current(&session);
        let result = consistent_step(&mut session, "delete", delete(planet));
        assert_eq!(
            result.entry.description.to_string(),
            format!("Deleted planet {name} #{planet}{moons}")
        );
        assert!(get_planet_page(session.doc(), planet).is_err(), "{planet}");
        session.undo().expect("undo").expect("an edit");
        assert_eq!(current(&session), changed, "{planet}");
        let page = get_planet_page(session.doc(), planet).expect("the planet");
        assert_eq!(page.class, "pc_ocean");
    }
}
