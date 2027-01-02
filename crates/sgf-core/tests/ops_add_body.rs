//! A planet or moon added to a save system, on the 4.x samples: each add's diff, the name it
//! is numbered with, byte-exact undo, the removal that takes it out again, and what is
//! refused.

use sgf_core::entity::EntityKind;
use sgf_core::ops::{BodyName, BodyNaming, GivenName, NewBody, NewModifier, Op, OpError};
use sgf_core::session::OpResult;
use sgf_core::views::OrbitPlacement;

use crate::common;
use common::diff::snapshot_step;
use common::examples::{ADDED_BODY, meissa_v, sol_habitat};
use common::{current, open, open_4_5, open_edited_sample, text};

fn body(class: &str, size: u32) -> NewBody {
    NewBody {
        class: class.to_owned(),
        size,
        moon_of: None,
        ..NewBody::default()
    }
}

fn moon(class: &str, size: u32, of: u32) -> NewBody {
    NewBody {
        moon_of: Some(of),
        ..body(class, size)
    }
}

fn add(system: u32, spec: NewBody, radius: f64, angle: f64) -> Op {
    Op::AddBody {
        system,
        spec,
        at: OrbitPlacement { radius, angle },
    }
}

/// The planet an add wrote.
fn added(result: &OpResult) -> u32 {
    result.created.planets[0]
}

/// The literal keys of a name's `NUMERAL` variables, outermost last.
fn numerals(entry: &str) -> Vec<&str> {
    entry
        .split("key=\"NUMERAL\"")
        .skip(1)
        .filter_map(|rest| rest.split("key=\"").nth(1)?.split('"').next())
        .collect()
}

/// Alaria (169) is the player's home system. Its planets all have fixed names, so the first
/// numbered one is I, named after the system. The planet lies past the inner radius of 215,
/// which grows to 270.
#[test]
fn a_planet_added_to_an_owned_system() {
    let mut session = open_4_5();
    let spec = NewBody {
        deposits: vec!["d_mineral_fields".to_owned(), "d_rich_mountain".to_owned()],
        ..body("pc_desert", 12)
    };
    let result = snapshot_step(
        &mut session,
        "planet_added_to_owned_169",
        add(169, spec, 240.0, 200.0),
    );
    let id = added(&result);
    assert_eq!(id, ADDED_BODY, "the lowest dead slot, one generation on");
    assert_eq!(
        result.entry.description.to_string(),
        format!(
            "Added planet Alari system I #{id} to Alari system #169 (pc_desert, size 12) at orbit 240 at 200°, \
             with 2 deposits; set the inner radius of Alari system #169 from 215 to 270"
        )
    );
    assert_eq!(result.details_stale, [169]);
    let entry = common::entity_text(&session, EntityKind::Planet, id);
    assert!(entry.contains("key=\"SPEC_Alari_system\""), "{entry}");
    assert_eq!(numerals(&entry), ["I"]);
    assert!(!entry.contains("	binary_flags"), "{entry}");
}

/// Meissa (408), which nobody owns, numbers its planets I to IV, so the new one is Meissa V.
/// It lies inside Meissa I, so the radius stays.
#[test]
fn a_planet_added_to_an_unowned_system_takes_the_next_numeral() {
    let mut session = open_4_5();
    let result = snapshot_step(&mut session, "planet_added_to_unowned_408", meissa_v());
    let id = added(&result);
    assert_eq!(
        result.entry.description.to_string(),
        format!(
            "Added planet Meissa V #{id} to Meissa #408 (pc_barren, size 10) at orbit 45 at 300°, \
             with 1 deposit"
        )
    );
    let entry = common::entity_text(&session, EntityKind::Planet, id);
    assert!(entry.contains("key=\"Meissa\""), "{entry}");
    assert_eq!(numerals(&entry), ["V"]);
}

/// An asteroid is called one, by both halves of the name it takes from the save's pool, and so
/// are its move and its deletion.
#[test]
fn an_asteroid_is_described_by_its_whole_name() {
    let mut session = open_4_5();
    let spec = NewBody {
        naming: BodyNaming::Asteroid,
        ..body("pc_asteroid", 5)
    };
    let result = session
        .apply(add(408, spec, 90.0, 10.0))
        .expect("an asteroid");
    let id = added(&result);
    assert_eq!(
        result.entry.description.to_string(),
        format!(
            "Added asteroid LR-9-Y71 #{id} to Meissa #408 (pc_asteroid, size 5) at orbit 90 at 10°"
        )
    );
    let moved = session
        .apply(Op::MoveBody {
            system: 408,
            body: id,
            radius: 95.0,
            angle: 10.0,
        })
        .expect("moved");
    let moved = moved.entry.description.to_string();
    assert!(
        moved.starts_with(&format!("Moved asteroid LR-9-Y71 #{id} ")),
        "{moved}"
    );
    let name = "Far Rock".to_owned();
    session
        .apply(Op::RenameBody { body: id, name })
        .expect("renamed");
    let deleted = session.apply(Op::DeleteBody { body: id }).expect("deleted");
    assert_eq!(
        deleted.entry.description.to_string(),
        format!("Deleted asteroid Far Rock #{id}")
    );
}

/// Meissa IV (138) has no moons. Its first is Meissa IVa, with the moon bit and `moon_of`,
/// and Meissa IV gains a `moons` list; the second is Meissa IVb. The first reaches 160, past
/// Meissa IV but inside the inner radius of 175, so the radii stay. The second takes a slot past
/// the table's end, so it comes first in the ascending list.
#[test]
fn moons_added_to_a_planet_are_lettered_in_turn() {
    let mut session = open_4_5();
    let first = snapshot_step(
        &mut session,
        "moon_added_to_138",
        add(408, moon("pc_barren", 6, 138), 15.0, 90.0),
    );
    let a = added(&first);
    assert_eq!(
        first.entry.description.to_string(),
        format!(
            "Added moon Meissa IVa #{a} of Meissa IV #138 in Meissa #408 (pc_barren, size 6) at orbit 15 at 90°"
        )
    );
    assert!(
        text(&session).contains("\t\tinner_radius=175\n\t\touter_radius=275\n"),
        "the radii stay"
    );
    let entry = common::entity_text(&session, EntityKind::Planet, a);
    assert!(entry.contains("binary_flags=576"), "{entry}");
    assert!(entry.contains("moon_of=138"), "{entry}");
    assert_eq!(numerals(&entry), ["IV", "a"]);

    let second = session
        .apply(add(408, moon("pc_frozen", 5, 138), 20.0, 180.0))
        .expect("a second moon");
    let b = added(&second);
    assert_eq!(
        numerals(&common::entity_text(&session, EntityKind::Planet, b)),
        ["IV", "b"]
    );
    let parent = common::entity_text(&session, EntityKind::Planet, 138);
    assert!(
        parent.contains(&format!("moons=\n\t\t\t{{\n\t\t\t\t{b} {a} \n")),
        "{parent}"
    );
}

/// System 8 of the 4.4 sample is owned and numbers its planets to VIII; its gas giant VI
/// (151) has moons a to c. A planet and a moon take IX and d.
#[test]
fn a_planet_and_a_moon_added_on_the_4_4_sample() {
    let mut session = open();
    let planet = snapshot_step(
        &mut session,
        "planet_added_to_4_4_system_8",
        add(8, body("pc_toxic", 15), 210.0, 45.0),
    );
    assert_eq!(
        numerals(&common::entity_text(
            &session,
            EntityKind::Planet,
            added(&planet)
        )),
        ["IX"]
    );
    let moon = snapshot_step(
        &mut session,
        "moon_added_to_4_4_planet_151",
        add(8, moon("pc_barren", 7, 151), 30.0, 10.0),
    );
    assert_eq!(
        numerals(&common::entity_text(
            &session,
            EntityKind::Planet,
            added(&moon)
        )),
        ["VI", "d"]
    );
}

#[test]
fn a_typed_name_and_a_ring_are_written_as_given() {
    let mut session = open_4_5();
    let spec = NewBody {
        naming: BodyNaming::Named(GivenName {
            name: BodyName::Typed("New Hope".to_owned()),
            fixed: false,
        }),
        ring: true,
        ..body("pc_gas_giant", 20)
    };
    let result = session
        .apply(add(408, spec, 250.0, 10.0))
        .expect("a named ringed giant");
    let entry = common::entity_text(&session, EntityKind::Planet, added(&result));
    assert!(
        entry.contains("key=\"New Hope\"\n\t\t\t\tliteral=yes"),
        "{entry}"
    );
    assert!(entry.contains("binary_flags=320"), "{entry}");
}

/// A body added and deleted leaves the bytes as they were, once the inner radius the add grew
/// is set back, and the same add after that writes what it wrote.
#[test]
fn a_body_added_and_deleted_leaves_the_bytes_as_they_were() {
    let cases = [
        (meissa_v(), None),
        (add(169, body("pc_desert", 12), 240.0, 200.0), Some(215.0)),
        (add(408, moon("pc_barren", 6, 138), 15.0, 90.0), None),
    ];
    for (op, grown_from) in cases {
        let mut session = open_4_5();
        let before = current(&session);
        let result = session.apply(op.clone()).expect("add");
        let with_body = current(&session);
        let body = added(&result);
        session.apply(Op::DeleteBody { body }).expect("delete it");
        if let Some(radius) = grown_from {
            session
                .apply(Op::SetInnerRadius {
                    system: 169,
                    radius,
                })
                .expect("the radius as it was");
        }
        assert_eq!(current(&session), before, "{op:?}");
        session.apply(op.clone()).expect("add it again");
        assert_eq!(current(&session), with_body, "{op:?}");
    }
}

/// A habitat orbits its planet without the moon bit, as a planet orbits a companion star. Planet 327
/// of the 4.4 sample is such a star, with planets of its own.
#[test]
fn a_planet_with_a_habitat_takes_a_moon_and_a_star_does_not() {
    let mut session = open_4_5();
    session.apply(sol_habitat()).expect("a habitat");
    let result = session
        .apply(add(169, moon("pc_barren", 5, 4), 20.0, 0.0))
        .expect("a moon of its planet");
    let entry = common::entity_text(&session, EntityKind::Planet, added(&result));
    assert!(entry.contains("\t\t\tmoon_of=4\n"), "{entry}");

    common::assert_refusals(
        &mut open(),
        [(
            add(278, moon("pc_barren", 5, 327), 20.0, 0.0),
            "Can't add a moon to Proxima Centauri #327, because it's a star. A moon needs a planet to orbit.",
        )],
    );
}

/// Each vanilla class the game makes an asteroid is one without an install to say so, whatever
/// the body is called.
#[test]
fn an_asteroid_is_told_by_its_class() {
    for class in [
        "pc_asteroid",
        "pc_ice_asteroid",
        "pc_rare_crystal_asteroid",
        "pc_crystal_asteroid",
        "pc_cutholoid",
        "pc_junk",
    ] {
        let mut session = open_4_5();
        let spec = NewBody {
            naming: BodyNaming::Asteroid,
            ..body(class, 5)
        };
        let result = session.apply(add(408, spec, 90.0, 10.0)).expect(class);
        let said = result.entry.description.to_string();
        assert!(said.starts_with("Added asteroid LR-9-Y71 #"), "{said}");

        let id = added(&result);
        let name = "Far Rock".to_owned();
        session
            .apply(Op::RenameBody { body: id, name })
            .expect("renamed");
        let refused = (
            add(408, moon("pc_barren", 5, id), 10.0, 0.0),
            "There can't be moons round an asteroid.",
        );
        common::assert_refusals(&mut session, [refused]);
    }
}

#[test]
fn adds_and_removals_are_refused() {
    let mined = NewModifier {
        modifier: "harvested_resources_mining".to_owned(),
        days: vec![360],
        multiplier: None,
        feature: None,
    };
    let mut session = open_4_5();
    let refusals = [
        (
            add(99_999, body("pc_desert", 12), 50.0, 0.0),
            "System #99999 doesn't exist.",
        ),
        (
            add(408, moon("pc_barren", 5, 134), 20.0, 0.0),
            "Can't add a moon to Meissa #134, because it's a star. A moon needs a planet to orbit.",
        ),
        (
            add(169, moon("pc_barren", 5, 3), 10.0, 0.0),
            "Can't add a moon to planet #3, because it's a moon itself.",
        ),
        (
            add(408, moon("pc_barren", 5, 2), 10.0, 0.0),
            "Planet #2 isn't in system #408.",
        ),
        (
            add(216, moon("pc_barren", 5, 29), 10.0, 0.0),
            "There can't be moons round an asteroid.",
        ),
        (
            add(408, body("pc_desert", 0), 50.0, 0.0),
            "A planet's size can't be zero.",
        ),
        (
            add(408, body("", 10), 50.0, 0.0),
            "Nothing was entered for a planet class.",
        ),
        (
            add(
                408,
                NewBody {
                    ring: true,
                    ..moon("pc_barren", 5, 138)
                },
                15.0,
                0.0,
            ),
            "Can't give a moon a ring.",
        ),
        (
            add(408, body("pc_desert", 10), 0.0, 0.0),
            "Use a number above 0 for a body's orbit.",
        ),
        (
            add(
                408,
                NewBody {
                    modifiers: vec![mined.clone(), mined],
                    ..body("pc_desert", 10)
                },
                50.0,
                0.0,
            ),
            "Can't use \"harvested_resources_mining\" twice as a modifier.",
        ),
    ];
    common::assert_refusals(&mut session, refusals);

    let planet = session.apply(meissa_v()).expect("a planet");
    let id = added(&planet);
    session
        .apply(add(408, moon("pc_barren", 5, id), 15.0, 0.0))
        .expect("a moon of it");
    let error = session
        .apply(Op::DeleteBody { body: id })
        .expect_err("it has a moon");
    assert_eq!(
        error.message(),
        "Can't delete Meissa V #16777273 yet, because it has moons. Delete its moons first."
    );
}

#[test]
fn an_ironman_save_takes_a_planet() {
    let mut session =
        open_edited_sample(common::SAMPLE_4_5, |_, meta| meta.push_str("ironman=yes\n"));
    session
        .apply(meissa_v())
        .expect("an Ironman save takes a planet");
}

/// Moon 23 of system 463 is deleted, so the planet added after it takes its slot one
/// generation on. The details list the new planet once and the deleted moon not at all, the
/// moon cannot be deleted again, and taking the new planet out leaves the system as the
/// delete left it.
#[test]
fn a_planet_added_in_a_deleted_moons_slot_is_listed_once() {
    let mut session = open_4_5();
    session
        .apply(Op::DeleteBody { body: 23 })
        .expect("delete the moon");
    let after_delete = common::planet_ids(&session, 463);
    let result = session
        .apply(add(463, body("pc_barren", 10), 60.0, 0.0))
        .expect("a planet");
    let id = added(&result);
    assert_eq!(
        id,
        23 | 1 << 24,
        "the deleted moon's slot, one generation on"
    );
    let ids = common::planet_ids(&session, 463);
    assert_eq!(ids.iter().filter(|&&p| p == id).count(), 1, "{ids:?}");
    assert!(!ids.contains(&23), "{ids:?}");
    assert_eq!(ids.len(), after_delete.len() + 1, "{ids:?}");
    let error = session
        .apply(Op::DeleteBody { body: 23 })
        .expect_err("the moon is gone");
    assert!(matches!(error, OpError::UnknownPlanet(23)), "{error}");

    session
        .apply(Op::DeleteBody { body: id })
        .expect("take it out again");
    assert_eq!(common::planet_ids(&session, 463), after_delete);
}
