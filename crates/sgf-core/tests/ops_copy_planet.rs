//! Save planets copied as specs and pasted as new bodies, on the 4.x samples: the paste's
//! diff, what the pasted bodies read back as, byte-exact undo, a copy taken from
//! the 4.4 sample into the 4.5 one, and what is refused.

use sgf_core::entity::EntityKind;
use sgf_core::ops::{BodyName, BodyNaming, GivenName, NewBody, NewModifier, Op};
use sgf_core::session::{OpResult, Session};
use sgf_core::views::OrbitPlacement;

use crate::common;
use common::diff::snapshot_step;
use common::edit::open_4_5_edited;
use common::{current, open, open_4_5};

/// Gas giant 10 of Alari (169) has moons 11, 12 and 13, a deposit and the extensive moon
/// system feature with no timed item. Kazam (216) has 14 bodies and nobody's colony.
const GIANT: u32 = 10;
const KAZAM: u32 = 216;

/// The first planet a paste wrote.
fn pasted(result: &OpResult) -> u32 {
    result.created.planets[0]
}

fn copy(session: &Session, bodies: &[u32]) -> Vec<NewBody> {
    session
        .save("errors.doing.copy_planets")
        .expect("a save")
        .copy_bodies(bodies)
        .expect("a copy")
}

/// `copy` with each moon's placement rounded, which reading back from the written point
/// can move in the last decimal.
fn rounded(mut copy: NewBody) -> NewBody {
    for moon in &mut copy.moons {
        moon.at = OrbitPlacement {
            radius: (moon.at.radius * 100.0).round() / 100.0,
            angle: (moon.at.angle * 100.0).round() / 100.0,
        };
    }
    copy
}

/// Assert that body `id` of `session` copies back as `expected`.
#[track_caller]
fn reads_back(session: &Session, id: u32, expected: &NewBody) {
    let read = copy(session, &[id]).remove(0);
    assert_eq!(rounded(read), rounded(expected.clone()));
}

#[test]
fn a_planet_with_its_moons_model_modifier_and_feature_is_pasted_whole() {
    let mut source = open_4_5();
    source
        .apply(Op::SetBodyModel {
            body: GIANT,
            entity: Some("gas_giant_05_entity".to_owned()),
        })
        .expect("a model");
    source
        .apply(Op::SetBodyLandscape {
            body: GIANT,
            landscape: Some("pc_junkheap".to_owned()),
        })
        .expect("a landscape");
    source
        .apply(Op::AddBodyModifier {
            body: GIANT,
            modifier: "harvested_resources_mining".to_owned(),
            days: vec![360],
            feature: None,
            flags: Vec::new(),
        })
        .expect("a modifier");
    let copies = copy(&source, &[GIANT]);
    let [giant] = copies.as_slice() else {
        panic!("one copy, not {copies:?}");
    };
    assert_eq!(giant.class, "pc_gas_giant");
    assert_eq!(giant.moon_of, None);
    assert_eq!(
        giant.naming,
        BodyNaming::Named(GivenName {
            name: BodyName::Fixed("HUM1_PLANET_UltraksPoint".to_owned()),
            fixed: false,
        })
    );
    assert_eq!(giant.entity_name.as_deref(), Some("gas_giant_05_entity"));
    assert_eq!(giant.picture.as_deref(), Some("pc_junkheap"));
    assert_eq!(giant.deposits.len(), 1);
    assert_eq!(giant.moons.len(), 3);
    assert_eq!(
        giant.modifiers,
        [
            NewModifier {
                modifier: "harvested_resources_mining".to_owned(),
                days: vec![360],
                multiplier: None,
                feature: None,
            },
            NewModifier {
                modifier: "extensive_moon_system".to_owned(),
                days: Vec::new(),
                multiplier: None,
                feature: Some("pm_extensive_moon_system".to_owned()),
            },
        ]
    );

    let mut session = open_4_5();
    let op = session
        .save("errors.doing.paste_planets")
        .expect("a save")
        .paste_bodies_op(KAZAM, &copies, None)
        .expect("a paste");
    let result = snapshot_step(&mut session, "paste_giant_into_216", op);
    assert!(
        result
            .entry
            .description
            .to_string()
            .contains("with 3 moons and "),
        "{}",
        result.entry.description
    );
    let id = pasted(&result);
    reads_back(&session, id, giant);
    assert_eq!(
        flags(&session, id) & 1,
        0,
        "the giant's fixed key has no fixed-name bit"
    );

    // An added planet is refused while it has moons, so they go first.
    for &body in result.created.planets.iter().rev() {
        session.apply(Op::DeleteBody { body }).expect("delete it");
    }
    session
        .apply(Op::SetInnerRadius {
            system: KAZAM,
            radius: 230.0,
        })
        .expect("the radius as it was");
    assert_eq!(current(&session), session.doc().original());
    while session.undo().expect("undo").is_some() {}
    assert_eq!(current(&session), session.doc().original());
}

/// The game can hold a modifier many times over in one item, or a part of it.
#[test]
fn a_modifiers_multiplier_is_pasted_with_it() {
    let item = |multiplier: &str, days: &str| {
        format!(
            "\t\t\t\t\t\n\t\t\t\t\t{{\n{multiplier}\t\t\t\t\t\tmodifier=\"drone_deviancy\"\n\t\t\t\t\t\tdays={days}\n\t\t\t\t\t}}\n \n"
        )
    };
    let items = [
        item("\t\t\t\t\t\tmultiplier=50\n", "-1"),
        item("\t\t\t\t\t\tmultiplier=0.53846\n", "-1"),
        item("", "360"),
    ]
    .concat()
    .replace(" \n\t\t\t\t\t\n", " \n");
    let block = format!(
        "\t\t\ttimed_modifier=\n\t\t\t{{\n\t\t\t\titems=\n\t\t\t\t{{\n{items}\t\t\t\t}}\n\t\t\t}}\n"
    );
    let source = open_4_5_edited(|gamestate| {
        let at = gamestate.find("\nplanets=\n").expect("the planets");
        let orbit = "\t\t\torbit=95\n";
        let at = at + gamestate[at..].find(orbit).expect("planet 4") + orbit.len();
        gamestate.insert_str(at, &block);
    });
    let copies = copy(&source, &[4]);
    let modifier = |multiplier, days| NewModifier {
        modifier: "drone_deviancy".to_owned(),
        days: vec![days],
        multiplier,
        feature: None,
    };
    let held = [
        modifier(Some(50.0), -1),
        modifier(Some(0.53846), -1),
        modifier(None, 360),
    ];
    assert_eq!(copies[0].modifiers, held);

    let mut session = open_4_5();
    let op = session
        .save("errors.doing.paste_planets")
        .expect("a save")
        .paste_bodies_op(KAZAM, &copies, None)
        .expect("a paste");
    let result = session.apply(op).expect("the paste");
    let id = pasted(&result);
    let text = common::entity_text(&session, EntityKind::Planet, id);
    assert!(text.contains(&block), "{text}");
    reads_back(&session, id, &copies[0]);
}

#[test]
fn a_colonised_planet_is_copied_without_its_colony() {
    let mut session = open_4_5();
    let copies = copy(&session, &[402]);
    assert_eq!(
        copies[0].naming,
        BodyNaming::Numbered,
        "Linkirk I is numbered again"
    );
    let op = session
        .save("errors.doing.paste_planets")
        .expect("a save")
        .paste_bodies_op(KAZAM, &copies, None)
        .expect("a paste");
    let result = session.apply(op).expect("the paste");
    let entry = common::entity_text(&session, EntityKind::Planet, pasted(&result));
    for key in ["colony=", "owner=", "controller=", "fallen_empire_world"] {
        assert!(!entry.contains(key), "{key} in {entry}");
    }
    assert!(entry.contains("planet_class=\"pc_arid\""), "{entry}");
    reads_back(&session, pasted(&result), &copies[0]);
}

/// Gas giant 99 of Tharbarite (140), with moons 100 and 101, pasted beside itself.
#[test]
fn a_copy_goes_to_a_point_in_its_own_system() {
    let mut session = open_4_5();
    let copies = copy(&session, &[99]);
    let at = OrbitPlacement {
        radius: 200.0,
        angle: 45.0,
    };
    let op = session
        .save("errors.doing.paste_planets")
        .expect("a save")
        .paste_bodies_op(140, &copies, Some(at))
        .expect("a paste");
    assert!(matches!(&op, Op::AddBody { at: placed, .. } if *placed == at));
    let result = snapshot_step(&mut session, "paste_99_into_140_at", op);
    reads_back(&session, pasted(&result), &copies[0]);
}

#[test]
fn a_moon_goes_with_its_planet_and_alone_becomes_a_planet() {
    let mut session = open_4_5();
    let group = copy(&session, &[100, 99, 402]);
    assert_eq!(group.len(), 2, "moon 100 goes with planet 99");
    assert_eq!(group[0].moons.len(), 2);
    let op = session
        .save("errors.doing.paste_planets")
        .expect("a save")
        .paste_bodies_op(KAZAM, &group, None)
        .expect("a paste");
    let Op::Batch { ops, .. } = &op else {
        panic!("a batch, not {op:?}");
    };
    assert_eq!(ops.len(), 2);
    session.apply(op).expect("the group");

    let moon = copy(&session, &[100]).remove(0);
    assert_eq!(moon.moon_of, None);
    assert!(!moon.ring && moon.moons.is_empty());
    session
        .apply(
            session
                .save("errors.doing.paste_planets")
                .expect("a save")
                .paste_bodies_op(KAZAM, &[moon], None)
                .expect("op"),
        )
        .expect("the moon as a planet");
}

/// A paste reports each planet it wrote before that planet's moons, in the order it wrote
/// them. An undo reports nothing created, and a redo reports the same bodies again.
#[test]
fn a_paste_reports_the_planets_and_moons_it_created() {
    let mut session = open_4_5();
    let group = copy(&session, &[99, 402]);
    let op = session
        .save("errors.doing.paste_planets")
        .expect("a save")
        .paste_bodies_op(KAZAM, &group, None)
        .expect("a paste");
    let result = session.apply(op).expect("the group");
    let created = result.created.clone();
    assert_eq!(created.planets.len(), 4, "{created:?}");
    assert!(created.systems.is_empty() && created.megastructures.is_empty());
    let moons_of = |planet: u32| {
        let moon_of = format!(
            "moon_of={planet}
"
        );
        created
            .planets
            .iter()
            .filter(|&&body| {
                common::entity_text(&session, EntityKind::Planet, body).contains(&moon_of)
            })
            .count()
    };
    assert_eq!(moons_of(created.planets[0]), 2);
    assert_eq!(moons_of(created.planets[3]), 0);

    let undone = session.undo().expect("undo").expect("an undo");
    assert_eq!(undone.created, Default::default());
    let redone = session.redo().expect("redo").expect("a redo");
    assert_eq!(redone.created, created);
}

/// Earth (3) and the Moon (4) of the 4.4 sample, pasted into the 4.5 sample.
#[test]
fn a_copy_from_one_save_is_pasted_into_another() {
    let copies = copy(&open(), &[3]);
    assert_eq!(
        copies[0].naming,
        BodyNaming::Named(GivenName {
            name: BodyName::Fixed("NAME_Earth".to_owned()),
            fixed: true,
        }),
        "Earth holds the fixed-name bit"
    );
    assert_eq!(copies[0].moons.len(), 1);
    let mut session = open_4_5();
    let op = session
        .save("errors.doing.paste_planets")
        .expect("a save")
        .paste_bodies_op(KAZAM, &copies, None)
        .expect("a paste");
    let result = session.apply(op).expect("the paste");
    let earth = pasted(&result);
    reads_back(&session, earth, &copies[0]);
    assert_eq!(flags(&session, earth) & 1, 1, "a fixed name keeps its bit");
    session.undo().expect("undo").expect("the paste");
    assert_eq!(current(&session), session.doc().original());
}

#[test]
fn stars_megastructures_and_empty_pastes_are_refused() {
    let session = open_4_5();
    let refusals = [
        (
            86,
            "Can't copy Trenacca #86, because it's a star. Only a planet or moon can be copied.",
        ),
        (
            936,
            "Can't copy Sargas II #936, because it has a megastructure.",
        ),
        (
            6268,
            "Can't copy paradisiacal habitat science #6268, because it has a megastructure.",
        ),
        (
            6267,
            "Can't copy paradisiacal habitat science #6268, because it has a megastructure.",
        ),
        (
            2445,
            "Can't move or copy Ring Section #2445 on its own, because it's part of a ring world.",
        ),
    ];
    for (body, message) in refusals {
        let error = session
            .save("errors.doing.copy_planets")
            .expect("a save")
            .copy_bodies(&[body])
            .expect_err(message);
        assert_eq!(error.to_string(), message);
    }
    let copies = copy(&session, &[402]);
    let error = session
        .save("errors.doing.paste_planets")
        .expect("a save")
        .paste_bodies_op(KAZAM, &[], None)
        .expect_err("none");
    assert_eq!(error.to_string(), "Nothing was chosen to edit.");
    let error = session
        .save("errors.doing.paste_planets")
        .expect("a save")
        .paste_bodies_op(99_999, &copies, None)
        .expect_err("no system");
    assert_eq!(error.to_string(), "System #99999 doesn't exist.");
}

/// Planet `id`'s `binary_flags`, 0 when it writes none.
fn flags(session: &Session, id: u32) -> u32 {
    const KEY: &str = "\n\t\t\tbinary_flags=";
    let entity = common::entity_text(session, EntityKind::Planet, id);
    entity.find(KEY).map_or(0, |at| {
        let rest = &entity[at + KEY.len()..];
        rest.lines()
            .next()
            .unwrap_or_default()
            .parse()
            .expect("a number")
    })
}

/// Asteroid 1271 of Nihal (76) takes a name from the save's pool of asteroid names in
/// Kazam, and deleting it puts the name back.
#[test]
fn an_asteroid_is_named_from_the_pool() {
    let copies = copy(&open_4_5(), &[1271]);
    assert_eq!(copies[0].naming, BodyNaming::Asteroid, "{copies:?}");
    let mut session = open_4_5();
    let op = session
        .save("errors.doing.paste_planets")
        .expect("a save")
        .paste_bodies_op(KAZAM, &copies, None)
        .expect("a paste");
    let result = session.apply(op).expect("the paste");
    let asteroid = pasted(&result);
    let entry = common::entity_text(&session, EntityKind::Planet, asteroid);
    assert!(entry.contains("key=\"ASTEROID_NAME_FORMAT\""), "{entry}");
    assert!(!entry.contains("PLANET_NAME_FORMAT"), "{entry}");
    reads_back(&session, asteroid, &copies[0]);
    session
        .apply(Op::DeleteBody { body: asteroid })
        .expect("delete it");
    session
        .apply(Op::SetInnerRadius {
            system: KAZAM,
            radius: 230.0,
        })
        .expect("the radius as it was");
    assert_eq!(current(&session), session.doc().original());
}

/// The ids of every body a paste wrote, ascending.
fn all_pasted(result: &OpResult) -> Vec<u32> {
    let mut ids = result.created.planets.clone();
    ids.sort_unstable();
    ids
}

/// Three planets pasted as one batch into Kazam, which has 14 bodies, on a session whose
/// details were built first, as the app's are: the details list all 20 without a reload.
#[test]
fn a_pasted_group_shows_in_the_live_details() {
    let mut session = open_4_5();
    session.warm_details().expect("build details");
    let copies = copy(&session, &[10, 402, 1271]);
    let op = session
        .save("errors.doing.paste_planets")
        .expect("a save")
        .paste_bodies_op(KAZAM, &copies, None)
        .expect("a paste");
    let result = session.apply(op).expect("the paste");
    assert!(
        result.details_stale.contains(&KAZAM),
        "{:?}",
        result.details_stale
    );
    let new = all_pasted(&result);
    assert_eq!(new.len(), 6, "three planets and three moons: {new:?}");

    let details = session.details().expect("the details");
    let listed: Vec<u32> = details
        .raw(KAZAM)
        .expect("Kazam's details")
        .planets
        .iter()
        .map(|p| p.id)
        .collect();
    assert_eq!(listed.len(), 20, "{listed:?}");
    for id in new {
        assert!(listed.contains(&id), "{id} missing from {listed:?}");
    }
}

/// Each `AddBody` of a pasted group's batch, as (radius, angle).
fn placements(op: &Op) -> Vec<(f64, f64)> {
    let Op::Batch { ops, .. } = op else {
        panic!("a batch, not {op:?}");
    };
    ops.iter()
        .map(|op| match op {
            Op::AddBody { at, .. } => (at.radius, at.angle),
            other => panic!("an add, not {other:?}"),
        })
        .collect()
}

/// A group lines up at one angle on increasing radii: from the point it was pasted at,
/// outward, or on the next free orbits past Kazam's reach at 0° without one.
#[test]
fn a_pasted_group_lines_up_at_one_angle() {
    let mut session = open_4_5();
    let copies = copy(&session, &[10, 402, 1271]);
    let at = OrbitPlacement {
        radius: 50.0,
        angle: 135.0,
    };
    for (given, angle) in [(None, 0.0), (Some(at), 135.0)] {
        let op = session
            .save("errors.doing.paste_planets")
            .expect("a save")
            .paste_bodies_op(KAZAM, &copies, given)
            .expect("a paste");
        let placed = placements(&op);
        assert_eq!(placed.len(), 3);
        assert!(placed.iter().all(|&(_, a)| a == angle), "{placed:?}");
        assert!(
            placed.windows(2).all(|pair| pair[0].0 < pair[1].0),
            "{placed:?}"
        );
        if given.is_some() {
            assert_eq!(placed[0].0, 50.0, "the first copy goes where it was pasted");
        }
    }
    let op = session
        .save("errors.doing.paste_planets")
        .expect("a save")
        .paste_bodies_op(KAZAM, &copies, Some(at))
        .expect("a paste");
    snapshot_step(&mut session, "paste_group_into_216_at_135", op);
}

/// Moon 100 of planet 99, given an asteroid's name from the save's pool, is copied as a moon
/// lettered after its planet, since a moon takes no asteroid name.
#[test]
fn a_moon_with_an_asteroid_name_is_copied_lettered() {
    let session = open_4_5_edited(|gamestate| {
        let from = "				key=\"LITHOID1_PLANET_OterrArrek\"
";
        assert!(gamestate.contains(from));
        let to = "				key=\"ASTEROID_NAME_FORMAT\"
				variables=
				{
					{
						key=\"prefix\"
						value=
						{
							key=\"QI778-\"
						}
					}
					{
						key=\"suffix\"
						value=
						{
							key=\"67\"
						}
					}
				}
";
        *gamestate = gamestate.replacen(from, to, 1);
    });
    let copies = copy(&session, &[99]);
    assert_eq!(copies[0].moons[0].spec.name, None, "{copies:?}");
    let mut session = open_4_5();
    let op = session
        .save("errors.doing.paste_planets")
        .expect("a save")
        .paste_bodies_op(KAZAM, &copies, None)
        .expect("a paste");
    let before = common::planet_ids(&session, KAZAM);
    session.apply(op).expect("the paste");
    let moons: Vec<String> = common::planet_ids(&session, KAZAM)
        .into_iter()
        .filter(|id| !before.contains(id))
        .map(|id| common::entity_text(&session, EntityKind::Planet, id))
        .filter(|entry| entry.contains("moon_of="))
        .collect();
    assert_eq!(moons.len(), 2, "{moons:?}");
    assert!(
        moons[0].contains("key=\"SUBPLANET_NAME_FORMAT\"")
            && !moons[0].contains("ASTEROID_NAME_FORMAT"),
        "{}",
        moons[0]
    );
}

/// Alpha Centauri's companion star 327 (system 278 of the 4.4 sample) is still refused as a
/// star when its system's planet list leaves it out.
#[test]
fn a_star_its_system_does_not_list_is_refused() {
    let session = common::open_edited(|gamestate| {
        let line = "\t\tplanet=327\n";
        assert_eq!(
            gamestate.matches(line).count(),
            1,
            "one planet line for 327"
        );
        *gamestate = gamestate.replacen(line, "", 1);
    });
    let error = session
        .save("errors.doing.copy_planets")
        .expect("a save")
        .copy_bodies(&[327])
        .expect_err("a star");
    assert_eq!(
        error.to_string(),
        "Can't copy Proxima Centauri #327, because it's a star. Only a planet or moon can be copied."
    );
}
